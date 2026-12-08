# Erschöpfende Literaturrecherche: Eingebettete lokale Rust-Retrieval- & Gedächtnis-Engine (Contextra)

**Stand:** Dezember 2026 | **Schwerpunkt:** arXiv 2023–2026 (inkl. kanonischer Grundlagenwerke)  
**Zielsystem:** Eingebettete Rust-Engine (CPU-only, AMD Ryzen 5 3500U 4C/8T AVX2, 8–9,6 GB RAM, NVMe/SATA-SSD, ext4/APFS/NTFS), typisch $10^3\text{–}10^5$ (max. $10^6$) Chunks, 384–1024d, überwiegend deutschsprachige Unternehmensdokumente, Gates: $\le 512\text{ MiB}$ RSS (100k×384), Hybrid p50 $\le 2\text{ ms}$ / p99 $\le 8\text{ ms}$, Kaltstart $\le 1\text{ s}$, Standard-Kriterium $\ge +0{,}02$ nDCG@10 auf beiden Goldsets.

---

## 1. Executive Summary

### Antworten auf die Querschnittsfragen (Q1–Q3)

- **Q1 — Welche drei verworfenen Verfahren sollten zurückgeholt werden?**
  1. **Score-Kalibrierung / Konvexe Kombination (CC) + Zero-Cost-QPP-Abstention:** RRF verwirft Score-Abstände und erklärt den gemessenen Recall@1-Verlust (81,2 % vs. 87,5 % Dense). Bruch et al. (`arXiv:2210.11934`) belegen konsistente nDCG-Gewinne durch kalibrierte konvexe Kombination normalisierter Scores bei minimalem Labelbedarf (< 5 %). Für das $\ge 20\,\%$-Unbeantwortbar-Goldset steigert Zero-Cost-QPP auf der Score-Verteilung (Score-Gap/Varianz) die Abstention-AUROC um bis zu +0,16 ohne Latenz-Overhead (`arXiv:2609.15578`).
  2. **Extraktive Kontextkompression auf Encoder-Basis (Provence / RECOMP-extractive):** Statt rein heuristischer Term-Dichte-Kürzung vereint **Provence** (`arXiv:2501.16214`, ICLR 2025) Cross-Encoder-Reranking und Satz-Pruning in einem Pass (~50 % Token-Reduktion ohne Qualitätsverlust, bis 2× LLM-Speedup) und übertrifft damit das $\le 70\,\%$-Token-Gate deutlich.
  3. **Extended RaBitQ (4-bit Multi-Bit) — bedingt für $10^5\text{–}10^6 \times 1024\text{d}$:** Für $\le 10^5 \times 384\text{d}$ (~38 MiB) bleibt SQ8 optimal. Bei $10^6 \times 1024\text{d}$ sprengt SQ8 (1 GiB) jedoch das 512-MiB-RSS-Gate; **Extended RaBitQ** (`arXiv:2409.09913`, SIGMOD 2025; Basis `arXiv:2405.12497`) übertrifft SQ8/PQ bei gleichem Byte-Budget und sichert RSS, Cache-Effizienz und Kaltstart. *(Weiterhin verworfen bleiben: SPLADE auf CPU, DiskANN, destruktive MinHash-Deduplikation bei Verträgen und Graph-Retrieval als Default.)*

- **Q2 — Welche drei beibehaltenen Verfahren/Parameter sind am schwächsten belegt und sollten zuerst gemessen werden?**
  1. **Freigabe-Gate „+0,02 nDCG@10 auf zwei Goldsets“ bei 50–60 Queries (K1) & deutsche LLM-as-Judge-Urteile (K2):** Power-Analysen (`arXiv:2305.02461`) zeigen, dass 50–60 Queries für $\Delta\text{nDCG@10} = 0{,}02$ massiv unterpowert sind (erforderlich: 200–600+ Queries); zudem droht Dense-Bias bei LLM-Judges (`arXiv:2408.08896`).
  2. **Statische Planwahl-Schwellen bei gefilterter Suche ($\sigma \cdot N \le 4096$, $\sigma \ge 0{,}5$) & ACORN-1 bei 1 % Selektivität (C1, C2):** Direkte Ursache für die gemessenen 809 µs (Ziel $\le 150\,\mu\text{s}$). NaviX (`arXiv:2506.23397`) und RACORN-1 (`arXiv:2607.00768`) zeigen, dass statisches globales $\sigma$ und naives ACORN-1 bei $\sigma \le 1\,\%$ versagen.
  3. **BM25F-Parameter ($k_1, b$, Überschriftengewicht 2,0), RRF-$k=60$ und der ungemessene 30-%-Compaction-Trigger (D3, A2, H5):** Für kurze Chunks (60–450 Wörter) sind $k_1 \approx 0{,}9, b \approx 0{,}4$ etabliert; $k=60$ nivelliert Top-Ränge in kurzen Pools; Lethe (`arXiv:2006.04777`) und GLORAN (`arXiv:2511.06061`) erfordern alters-/dichteabhängige Tombstone-Trigger.

- **Q3 — Welches einzelne Verfahren hat den größten erwarteten nDCG-Gewinn pro Implementierungsaufwand für deutsche Unternehmensdokumente auf CPU?**
  - **Im 2–8-ms-Hybrid-Budget (Aufwand S):** Wechsel von gewichtetem RRF ($k=60$) auf **kalibrierte Konvexe Kombination (CC) normalisierter Scores** (`arXiv:2210.11934`) kombiniert mit **BM25F-Tuning ($k_1=0{,}9, b=0{,}4$) + Regex-Pre-Tokenizer für Aktenzeichen/IBAN/§** (Block A1, D3, D6). Behebt den Recall@1-Verlust bei 0 ms Latenz-Overhead.
  - **Als optionaler 2nd-Stage-Pfad (35–60 ms Budget, Aufwand M):** Ein quantisierter (**INT8/ONNX**) kompakter mehrsprachiger Cross-Encoder ($\le 33\text{M}$ Parameter, z. B. `mmarco-mMiniLMv2`) bzw. **Provence**-Pruner (`arXiv:2501.16214`, Block A6/E7) liefert den größten absoluten nDCG@10-Sprung.

### Top-10-Prioritätenliste (nach Gewinn/Aufwand)

| Rang | Änderung (konkreter Parameter / Algorithmus) | Zielproblem / Nutzen | Quelle (arXiv-ID) | Aufwand |
| :--- | :--- | :--- | :--- | :--- |
| **1** | **RRF ($k=60$) $\to$ Konvexe Kombination (CC)** mit Min-Max/TMM-Normalisierung | Behebt Recall@1-Verlust (81,2 % vs. 87,5 % Dense), +nDCG bei 0 ms Overhead | `arXiv:2210.11934` | **S** |
| **2** | **Zufallsdaten als Recall-Gate abschaffen** $\to$ reale Text-Embeddings + Long-Tail-Queries | Eliminiert falschen Alarm (0,604 bei `ef=64` durch LID/Äquidistanz) | `arXiv:2412.01940` | **S** |
| **3** | **LoCoMo-Adapter auf Session-Granularität & Per-Conversation-Pooling** prüfen | Behebt gemessenen Adapter-Bug (Recall@5 = 0,0045) | `arXiv:2410.10813` | **S** |
| **4** | **BM25F auf $k_1=0{,}9, b=0{,}4$ + Regex-Pre-Tokenizer** (IBAN, `§ 4 Abs. 2`, Aktenzeichen) | Höhere Präzision auf kurzen dt. Chunks (60–450 W.) & exakten Kennungen | `arXiv:2402.03216` / Block D | **S** |
| **5** | **HNSW-Löschen: In-Neighbors + 2-Hop-Backfill (MERIT/MN-RU)** + Rebuild bei 30–50 % | Behebt Recall@10-Absturz nach 50 % Löschungen (0,436 $\to \ge 0{,}93$) | `arXiv:2407.07871`, `arXiv:2607.29173` | **M** |
| **6** | **Filtered ANN: Scan-Schwelle anheben (byte-basiert) + RACORN-1** (Adaptive Fallback) | Drückt 1-%-Filterlatenz von 809 µs in Richtung $\le 150\,\mu\text{s}$ | `arXiv:2607.00768`, `arXiv:2506.23397` | **M** |
| **7** | **LSM-Optimierung: Lazy-SST-Metadata + REMIX / Grafite-Range-Filter** | Schließt `lsm_open_close` (50,5 $\to$ 5 ms) & `range_scan` (3,83× vs. redb) | `arXiv:2101.10375`, `arXiv:2311.15380` | **M** |
| **8** | **Zero-Cost-QPP-Abstention** (Score-Gap/Varianz statt statischer Schwelle) | +0,16 Abstention-AUROC für $\ge 20\,\%$ unbeantwortbare Queries bei 0 ms | `arXiv:2609.15578` | **S** |
| **9** | **Selektives Datamarking** für `taint: suspicious`-Chunks + Hybrid-Schutz gegen Poisoning | Senkt Prompt-Injection-ASR von ~50 % auf $< 3\,\%$ bei minimalem Overhead | `arXiv:2403.14720`, `arXiv:2402.07867` | **S** |
| **10** | **Optionaler ONNX-INT8 Cross-Encoder ($\le 33\text{M}$) / Provence-Pruner** | Größter nDCG-Gewinn + ~50 % Token-Reduktion (als Opt-in 2nd-Stage) | `arXiv:2501.16214` | **M** |

---

## 2. Antworttabelle je Frage (A1–K5)

### Block A: Rangfusion und Kalibrierung

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A1. RRF vs. Einzel-Retriever & Konvexe Kombination (CC)** | **ändern auf konvexe Kombination (CC) mit Score-Normalisierung** | RRF verliert gegen den besten Einzel-Retriever (insb. bei Recall@1), wenn die Retriever stark unterschiedliche Qualität oder Score-Konfidenz haben, da RRF alle Score-Abstände verwirft. Bruch et al. zeigen auf MS MARCO & BEIR: Tuned CC übertrifft RRF konsistent in-domain und out-of-domain (z. B. MS MARCO nDCG@1000: CC **0,454** vs. RRF **0,425**, wobei ungewichtetes RRF teils unter reinem Dense lag). | `arXiv:2210.11934` (Bruch et al., ACM TOIS 2023); Cormack et al. (SIGIR 2009) | **hoch** (direkt in Rust ohne Latenz-Overhead implementierbar) | **S** |
| **A2. Sensitivität von `k=60` bei kleinen Pools (50–200)** | **ungeklärt (für 50–200 Pool + 3 Signale lokal testen; Tendenz: kleineres `k` oder Wechsel zu CC)** | `k=60` stammt aus TREC-Pilotstudien (Cormack et al., 2009) für tiefe Pools. Bruch et al. widerlegen die Annahme, RRF sei parameter-insensitiv: `k` und Kandidatenpool-Tiefe beeinflussen nDCG spürbar. Kleines `k` (z. B. 5–20) verstärkt Top-1/Top-3-Signale (gut für Recall@1), großes `k` (60) glättet stark und dämpft eindeutige Dense-Top-1-Treffer. | `arXiv:2210.11934` (Bruch et al., 2023); Cormack et al. (SIGIR 2009) | **hoch** (lokaler Grid-Search auf Goldsets in Minuten möglich) | **S** |
| **A3. Stichprobengröße & Few-Shot/Zero-Label-Kalibrierung** | **bestätigt (sehr kleine Label-Sets reichen für CC; Zero-Label via IDF/Score-Verteilung möglich)** | Bruch et al. zeigen hohe Sample-Effizienz von CC: **< 5 % der Trainingsdaten** (wenige gelabelte Queries) genügen, um den skalaren Mischparameter $\alpha$ stabil zu kalibrieren und RRF zu schlagen. Ohne Labels nutzen neuere Arbeiten Corpus-IDF-Statistiken (QARF, 2026) oder Score-Normalisierung (Min-Max, Z-Score, Percentile-Rank/PIT). 16 Queries sind jedoch statistisch zu klein für 3 Gewichte + `k` (hohes Overfitting-Risiko). | `arXiv:2210.11934` (Bruch et al., 2023); Rafeeq et al. (2026, QARF, SciTePress) | **hoch** (für 2–3 Gewichte reichen ~50–100 gelabelte Queries) | **S** |
| **A4. Query-adaptive Fusion (CPU-tauglich?)** | **ungeklärt (training-freie IDF-Heuristik testen; LLM-DAT zu langsam für ≤ 8 ms)** | Optimale Fusionsgewichte pro Query bilden **Intervalle statt Punkte**; statisches RRF liegt in 10–38 % der Queries bereits im Optimalintervall (Ma et al., 2026). LLM-basiertes DAT (`arXiv:2503.23013`) erreicht auf MLDR/MIRACL **74,3 nDCG@10** (92,5 % Oracle-Recovery), sprengt aber das 8-ms-CPU-Budget. Training-freies QARF (Corpus-IDF-basiert, < 0,1 ms CPU) steigert nDCG@10 auf BEIR ohne Training. | `arXiv:2503.23013` (Hsu & Tzeng, 2025); `arXiv:2610.12832` (Ma et al., 2026); Rafeeq et al. (2026, QARF) | **mittel** (IDF-Heuristik direkt übertragbar; Encoder/LLM-Prädiktoren zu langsam) | **M** |
| **A5. Konsens-/Overlap-Boost (CombMNZ-Varianten)** | **widerlegt (kein stabiler Vorteil gegenüber CC/RRF ohne strikte Score-Kalibrierung)** | CombMNZ multipliziert die Summe normalisierter Scores mit der Anzahl treffender Systeme (Chorus-Effekt). In neueren Hybrid-Benchmarks (2023–2025) ist CombMNZ anfällig für Skalen-Drift zwischen unbegrenztem BM25 und engem Cosine-Bereich; bei nur 2–3 heterogenen Signalen (inkl. schwächerem Graph-Signal) verstärkt der harte Multiplikator Rauschen. Tuned CC oder RRF sind robuster. | Fox & Shaw (1994); `arXiv:2210.11934` (Bruch et al., 2023) | **mittel** (im 3-Signal-Setup mit Graph-Signal besonders riskant) | **S** |
| **A6. Kleine Cross-Encoder-Reranker (≤ 150M, CPU < 100 ms)** | **bestätigt (mit ONNX + INT8 für Top-30 bis Top-50 machbar; aber außerhalb des 8-ms-Hybrid-Budgets)** | MiniLM-Klasse (~22–33M, z. B. `ms-marco-MiniLM-L-6-v2` / `mmarco-mMiniLMv2`) erreicht auf CPU **~35–60 ms** (p95) für ~50 Paare; Base-Modelle (~110M, `bge-reranker-base`) liegen bei **~90–150 ms**. ONNX Runtime + INT8-Quantisierung reduziert CPU-Latenz um **30–50 %** bei vernachlässigbarem nDCG-Verlust. Auf Ryzen 5 3500U (4C/8T AVX2, ohne AVX-512 VNNI) sind 50 Paare mit ≤ 33M-Modell in < 100 ms realistisch, 100 Paare eher > 100 ms. | ONNX/ORT-Benchmarks; Qdrant `cross-encode-rs`; `bge-reranker` / `mMiniLM` (keine einzelne kanonische arXiv-ID für Ryzen-3500U-CPU-Latenz verifiziert) | **mittel** (nur als optionaler 2nd-Stage-Reranker, nicht im 2–8 ms Kern-Query-Pfad) | **M** |
| **A7. LLM-basiertes Listwise-Reranking (0,5–3B) auf CPU** | **widerlegt (zu langsam für lokale CPU-Engine)** | Selbst kompakte 0,5B–3B-Modelle (z. B. Qwen2.5-0.5B/1.5B, Rank1) und Single-Token-Decoding (FIRST, `arXiv:2406.15657`, **21–50 % schneller** als autoregressives Decoding wie RankVicuna/RankZephyr) bleiben auf einer 4-Kern-CPU (Ryzen 5 3500U) durch Prefill-Compute und Speicherbandbreite im Bereich mehrerer hundert Millisekunden bis Sekunden für 20–50 Dokumente – Faktor 50–500× über dem 8-ms-Ziel. | `arXiv:2406.15657` (Reddy et al., EMNLP 2024); `arXiv:2309.15088` (RankVicuna); `arXiv:2312.02724` (RankZephyr); `arXiv:2502.18418` (Rank1) | **niedrig** (für CPU-only Embedded-Engine ungeeignet) | **L** |

---

### Block B: Vektorindex, Quantisierung und Löschen

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **B1** (Crossover N: HNSW vs. SQ8-Flat-Scan) | **bestätigt** (20.000 plausibel für 384d SQ8; bei 1024d ggf. niedriger ~5k–10k) | SQ8 reduziert Speicherbandbreite 4× ggü. f32; sequentieller AVX2-Scan streamt linear ($O(N\cdot d)$) ohne Cache-Misses, während HNSW unter Random-Memory-Latenz leidet. Bei $d=384$ sind $20\text{k} \times 384\text{ B} \approx 7{,}7\text{ MiB}$ (nahe L3-Cache/DRAM-Bandwidth-Sweetspot, p50 $\le 1\text{ ms}$). Bei $d \in [384, 768]$ liegt der typische f32-Crossover bei 2k–5k, mit SQ8-SIMD verschiebt er sich auf ~10k–50k (für 384d ist 20k konservativ und plausibel; ab >100k dominiert HNSW klar). | arXiv:1603.09320 (HNSW) | hoch | S |
| **B2** (Löschstrategien & 2-Hop-Repair bei 10–50 % Löschungen) | **ändern auf Tombstones + In-Place-Repair (2-Hop / MST / In-Neighbors) + Rebuild-Trigger** | Einfaches `partial_rebuild` / naive Tombstones verursachen *Zero In-Degree* (unreachable points) und *efSearch*-Inflation (2–3× Latenz). Stand der Technik 2024–2026 sind: (1) **FreshDiskANN** (`StreamingMerge`, stabiler Recall nach ~20 Zyklen à 10 % Delete/Insert), (2) **MN-RU** (unterdrückt unreachable points in HNSW), (3) **IP-DiskANN** (In-Place-Delete ohne Batch-Consolidation), (4) **CleANN** (query-adaptive cleaning, vermeidet >10× Throughput-Einbruch durch Global Consolidation), (5) **MERIT** (In-Neighbors + lokaler MST-Repair auf 2-Hop-Kandidaten mit Kosten nahe 1 Insert). Delete-and-Backfill über 2-Hop + Diversitäts-Pruning (RNG/$\alpha$-Pruning) ist Stand der Technik für lokales Repair, reicht aber ohne In-Neighbor-Tracking bei 50 % geclusterten Löschungen allein nicht aus. | arXiv:2105.09613, arXiv:2407.07871, arXiv:2502.13826, arXiv:2507.19802, arXiv:2607.29173 | hoch | M |
| **B3** (HNSW-Recall auf Text-Embeddings vs. Zufallsdaten; LID & Hubness) | **bestätigt** (Zufallsdaten sind als Recall-Gate ungeeignet) | Auf Zufallsdaten (Uniform/Gaussian) greift der *Curse of Dimensionality* (Äquidistanz, keine Cluster, hohe intrinsische Dimension), weshalb HNSW bei `ef=64` stark abfällt (wie gemessen: 0,604). Reale Text-Embeddings liegen auf niedrigdimensionalen Mannigfaltigkeiten mit stark variierender **Local Intrinsic Dimensionality (LID)** und **Hubness** ("Hub Highway"). Literatur zeigt: Die Einfügereihenfolge nach LID verschiebt HNSW-Recall um bis zu **12 Prozentpunkte**, und HNSW-Routing hängt primär an Hubs (nicht der Hierarchie). Recall-Gates müssen auf realen Embeddings (inkl. Long-Tail-Queries) laufen. | arXiv:2412.01940, Elliott & Clark 2024 (arXiv-ID nicht verifiziert) | hoch | S |
| **B4** (SQ8 vs. RaBitQ / Extended RaBitQ / BQ+Rescoring / PQ bei $\le 10^6$) | **ändern auf SQ8 behalten für $\le 10^5$, Extended RaBitQ (4-bit) evaluieren für $10^5\text{--}10^6$** | **SQ8** (4× Kompression, 1 B/dim) liefert nativ hohen Recall bei minimalem Rescoring und ist ideal für $\le 100\text{k} \times 384$ (~38 MiB). **RaBitQ (1-bit)** liefert 32× Kompression (1024d $\to$ ~136 B) mit $O(1/\sqrt{D})$-Fehlerbound und ~3× schnellerer Distanzberechnung, benötigt aber starkes Rescoring für >0,93 Recall. **Extended RaBitQ** (2–6 Bit/dim) schlägt SQ8/PQ bei gleichem Byte-Budget und erreicht hohen Recall ohne schweres Rescoring. **BQ + Rescoring** (>99 % rel. Recall bei $d \ge 1024$) schwächelt bei $d=384$ (<512d). **PQ** ist wegen Codebook-Training und Drift bei Streaming-Updates ungeeignet. Unterhalb von $10^6$ lohnt sich RaBitQ primär bei $d=1024$ für RSS/Cache-Effizienz und Kaltstart. | arXiv:2405.12497, arXiv:2409.09913 | hoch | M |
| **B5** (Matryoshka-Embeddings / Dimensionsreduktion 1024→256d + Rescoring) | **bestätigt** (sehr wirksam, wenn Modell MRL-trainiert ist) | **Matryoshka Representation Learning (MRL)** konzentriert Semantik in den führenden Dimensionen. Mehrsprachige MRL-Modelle wie `jina-embeddings-v3` (1024→256→32d) und `BGE-M3` erlauben 4× Speicherersparnis bei 256d. Ein zweistufiges Verfahren (ANN-Suche auf 256d/SQ8, Rescoring der Top-100 mit 1024d f32) gewinnt nahezu den gesamten nDCG@10-Verlust zurück. Grenze: Bei Low-Resource-Sprachen oder sehr aggressiver Kürzung (<256d) ohne Rescoring sinkt nDCG@10 messbar. | arXiv:2205.13147, arXiv:2409.10173, arXiv:2402.03216 | hoch | S |
| **B6** (Asynchroner Flat-Tail / Delta-Puffer; LSM-VEC & SPFresh) | **bestätigt** (Flat-Tail bis 8.192 Slots ist architektonisch stark) | Entkopplung von Write-Pfad und Graph-Index ist Stand der Technik. **SPFresh** (LIRE-Protokoll) und **LSM-VEC** (HNSW-Basisschicht in graph-orientiertem LSM-Tree, entkoppelt von Vektordaten) reduzieren Write-Amplification um bis zu **15×** und stabilisieren P99/P99.9-Latenzen. Bei einem Flat-Tail von 8.192 Slots (384d SQ8 $\approx 3{,}1\text{ MiB}$) kostet der zusätzliche lineare Scan <0,4 ms auf AVX2, eliminiert aber die synchronen 3,74 ms / 100 Inserts aus dem Commit-Pfad vollständig. | arXiv:2410.14452, arXiv:2505.17152 | hoch | M |
| **B7** (mmap-Snapshot ohne Deserialisierung, Kaltstart <1 s, Seitencache-Kosten) | **ungeklärt** (Mapping <1 ms, aber Hard Page Faults bei kaltem Cache kritisch) | `mmap()` selbst ist Zero-Deserialization (<1 ms), aber HNSW-Traversals sind zufällig (Pointer Chasing) und verursachen bei kaltem OS-Seitencache eine Kaskade von **Hard Page Faults** (P99-Spikes). Bei $100\text{k} \times 384$ (SQ8 ~38 MiB + Graph ~25 MiB $\approx 63\text{ MiB}$) ist ein sequentielles Pre-Warming via `MADV_WILLNEED` auf NVMe in <100 ms möglich ($\le 1\text{ s}$ problemlos erreichbar). Bei $10^6 \times 384$ (~630 MiB) sprengt ein Voll-Warmup das 512-MiB-RSS-Gate; hier sind Top-Layer-Pinning und Locality-Aware Node Reordering nötig. | Keine einzelne kanonische arXiv-ID für Ryzen/NVMe-Kaltstart; Konzepte aus mmap-HNSW/GoVector-Literatur | mittel | S–M |
| **B8** (Kostenformel für Graph-Rebuild bei <50 % lebenden Knoten) | **ungeklärt** (50 %-Schwelle als Daumenregel bestätigt, exakte Formel systemspezifisch) | Literatur nennt 15–30 % Tombstone-Anteil als Beginn beschleunigter Recall-/Latenz-Degradation und **50 %** als ökonomischen Kipppunkt (tote Knoten = lebender Speicher, kumulierte Suchlatenz-Strafe übersteigt Rebuild-Kosten). Für Compaction/Merge existieren Graph-Merge-Algorithmen (**IGTM/CGTM**), doch eine universelle geschlossene Kostenformel existiert nicht — sie muss aus gemessener Insert-Rate (3,74 ms/100), Query-Rate und Latenz-Overhead parametrisiert werden. | arXiv:2505.16064, arXiv:2612.03064 | mittel | S |

---

### Block C: Gefilterte Vektorsuche

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **C1: Schwellwerte & Kostenmodelle für Planwahl** | **Teilweise gedeckt, aber statisches globales $\sigma$ ist suboptimal.** Statische Schwellwerte (wie $\sigma \cdot N \le 4096$ oder $\sigma \ge 0{,}5$) versagen bei korrelierten/geclusterten Filtern. Stand der Forschung nutzt **lokale Selektivität** pro Graph-Hop (NaviX) oder **leichtgewichtige gelernte Kostenmodelle / Query-Router** statt fixer globaler Grenzen. | MoReVec/VLDB'26 zeigt, dass statische DBMS-Kostenmodelle (z. B. pgvector) häufig teure Graph-Scans wählen, obwohl exakte Scans schneller/genauer sind. NaviX schaltet adaptiv pro Iteration nach *lokaler* Nachbarschafts-Selektivität. Lernbasierte Router (Gan & Wang 2026; Xiong & Zhang 2026) kombinieren $N$, $d$, $\sigma$ und Verteilungsstatistiken. Bei $N = 10^6, \sigma = 1\,\%$ sind $\sigma \cdot N = 10\,000$ Vektoren im exakten Scan (AVX2, quantisiert/Int8/BQ) oft in $\sim 100\text{–}200\,\mu\text{s}$ machbar — die Schwelle 4096 ist für AVX2-Scans auf komprimierten Vektoren potenziell zu niedrig. | `arXiv:2403.04871` (ACORN), `arXiv:2506.23397` (NaviX), `arXiv:2602.11443` (MoReVec), `arXiv:2602.17914`, `arXiv:2606.19898`, VBASE (OSDI'23), Filtered-DiskANN (WWW'23), NHQ (NeurIPS'23) | **Hoch** (lokale Selektivität & kalibrierter Scan-Schwellwert direkt in Rust umsetzbar) | **Niedrig–Mittel** (Kalibrierung + lokaler Selektivitäts-Check: 1–2 Tage) |
| **C2: ACORN-1 vs. ACORN-$\gamma$ bei $\sigma \in [1\,\%, 10\,\%]$ & neuere Verfahren** | **ACORN-1 reicht bei $10\,\%$ gut aus, bricht aber bei $1\,\%$ ohne Index-Expansion/Fallback ein (Recall Collapse & hohe Latenz durch 2-Hop-Expansion).** ACORN-$\gamma$ hält $\sim 95\text{–}96\,\%$ Recall@10 bei $\sigma = 1\,\%$, kostet aber $\gamma \times$ mehr RAM/Build-Zeit. **Neuere Verfahren:** RACORN-1 (2026) verhindert Recall-Collapse bei $\le 1\,\%$ ohne $\gamma$-Expansion; für spezifische Filter schlagen SeRF/iRangeGraph/DSG sowie Partition-Indizes (IVF) ACORN. | ACORN-$\gamma$ erzielt $2\times\text{–}1000\times$ höheren Durchsatz als Baselines und $\sim 96\,\%$ Recall@10 bei $1\,\%$ Selektivität, benötigt aber $\gamma \cdot M$ Kanten. ACORN-1 ($\gamma = 1$) hat keinen Index-Overhead, aber bei $\sigma \le 1\,\%$ drohen isolierte „Inseln“ und teure 2-Hop-Distanzberechnungen (erklärt die 809 µs). **RACORN-1** (`arXiv:2607.00768`) erreicht $>0{,}95$ Recall bei $\sigma < 1\,\%$ durch *Adaptive Search Fallback* (gescheiterte Knoten als temporäre Brücken) und Stride-Sampling. | `arXiv:2403.04871` (ACORN), `arXiv:2607.00768` (RACORN), `arXiv:2602.11443` (MoReVec), `arXiv:2606.19898` | **Hoch** (RACORN-1-Heuristik passt exakt zum 8–9,6 GB RAM-Budget ohne $\gamma$-Overhead) | **Mittel** (RACORN-1-Fallback + Pruning/Quantisierung im 2-Hop: 3–5 Tage) |
| **C3: Korrelierte vs. unkorrelierte Filter & Benchmarks** | **Starker Leistungsunterschied:** Unkorrelierte (zufällig verteilte) Filter zerstören die Graph-Lokalität (tote Enden, hohe Latenz/Recall-Abfall), während korrelierte (semantisch geclusterte) Filter bei passendem Einstiegspunkt sehr schnell sind — aber bei falschem Einstiegspunkt (z. B. globales HNSW-Entry außerhalb des Clusters) ebenfalls scheitern. | **Big-ANN NeurIPS'23 Filtered Track (YFCC-10M, 192d CLIP, $>200\text{k}$ Tags):** ParlayANN (Open-Source-Sieger) erreichte **37.902 QPS** bei Recall@10 $\ge 90\,\%$ ($\sim 11\times$ schneller als FAISS-Baseline mit 3.032 QPS) durch Tag-basierte Hybrid-Indizes (Vamana für häufige, sequentiell für seltene Tags). **MoReVec** (`arXiv:2602.11443`) führt die *Global-Local Selectivity (GLS)*-Metrik ein, um Korrelation systematisch zu messen. | `arXiv:2409.17424` (Big-ANN'23), `arXiv:2602.11443` (MoReVec), `arXiv:2506.23397` (NaviX) | **Hoch** (Erklärt Verhalten realer Dokument-/Zeitstempel-Filter; GLS-Metrik für eigene Benchmarks nutzbar) | **Niedrig** (Benchmark-Suite mit korrelierten & unkorrelierten Filtern: 1–2 Tage) |
| **C4: Bereichsfilter auf Zeitstempeln (`valid_from`/`valid_to`)** | **Punkt-Zeitstempel ($t \in [l_q, r_q]$) sind durch SeRF, iRangeGraph, Window Filters und DSG (dynamisch) gelöst; echte Intervall-Überlappung (`valid_from`/`valid_to`) erfordert RRANN/Interval-Indizes (2026) oder Roaring-Bitmap-Vorfilterung + zeitliche Partitionierung.** | **Punkt-Ranges:** SeRF komprimiert $n$ Graphen auf $\mathcal{O}(n \log n)$ (2D Segment Graph); **DSG** (VLDB'25) und **WoW** (`arXiv:2508.18617`) ergänzen dynamische Inserts; **iRangeGraph** (`arXiv:2409.02571`) improvisiert Range-Graphen on-the-fly. **Intervall-Ranges (`[valid_from, valid_to]`):** **RRANN / MSTG** (`arXiv:2605.26474`, KDD'26) und **URNG/UG** (`arXiv:2606.11789`) lösen Containment/Overlap nativ im Graph. Für $\le 10^6$ Chunks im RAM ist aber ein spezialisierter Intervall-Graph oft Overkill gegenüber B-Tree/Interval-Tree $\to$ Roaring-Bitmap + schnellem Scan/RACORN. | `arXiv:2210.14958` (SeRF), `arXiv:2402.00943` (Window Filters), `arXiv:2409.02571` (iRangeGraph), `arXiv:2508.18617` (WoW), `arXiv:2605.26474` (MSTG), `arXiv:2606.11789` (URNG), DSG (VLDB'25) | **Mittel** (DSG/MSTG/URNG erhöhen Index-Komplexität und RAM; für $\le 10^6$ pragmatische Hybridlösung prüfen) | **Mittel–Hoch** (Pragmatische Bitmap+Scan-Optimierung: niedrig; DSG/MSTG-Graph: hoch, >2 Wochen) |

---

### Block D: Lexikalische Suche und deutsche Sprache

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs / Venues) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **D1. Decompounding-Effekt auf BM25 (Deutsch), beste Verfahren, Ganzwort-Indexierung?** | **Stark positiv; Ganzwort + Konstituenten (Hybrid-Indexierung) dringend empfohlen.** Frequenz-/N-Gramm-basiert (CharSplit) oder Lexikon+Regeln (jWordSplitter/BananaSplit) sind auf CPU am wirtschaftlichsten; gelernte Splitter (CompoundPiece) sind für BM25 unnötig schwer. | Automatische Komposita-Zerlegung steigert **MAP im Deutschen um ca. +11 % bis +23 %** (Braschler & Ripplinger 2004; bei kurzen Titel-Queries bis **+15 % bis +36 %** je nach Korpus/CLEF-Track). Hybrid-Indexierung (Ganzwort *und* Konstituenten) vermeidet Präzisionsverlust bei exakten Komposita-Treffern und steigert nDCG@10. | Braschler & Ripplinger (2004, *IR Journal*); Tuggener (2016, *CharSplit*); Riedl & Biemann (2016, *SECOS*); Minixhofer et al. (2023, `arXiv:2305.14214`, *EMNLP 2023*) | **Hoch** (direkt auf deutsche Unternehmensdokumente & Rust-Analyzer übertragbar) | **Gering** (Ist-Stand hat bereits Fugenlaut-Splitter; Ganzwort-Erhalt + CharSplit-N-Gramm-Fallback in Rust < 2 Tage) |
| **D2. Hilft Decompounding Dense Retrieval oder schadet es mehrsprachigen Embeddings?** | **Eher schädlich bei direkter Text-Zerlegung vor dem Embedding; niemals pauschal anwenden.** Mehrsprachige Encoder (XLM-R, BGE-M3, E5) nutzen eigene Subword-Tokenizer (SentencePiece/BPE). Externes Aufspalten im Fließtext zerstört gelernte Kontext- und Positionsmuster. | Standard-Subword-Tokenizer zerlegen seltene deutsche Komposita zwar oft morphologisch ungünstig (`arXiv:2305.14214`), aber Abhilfe schafft nur **Tokenizer-Integration während des Pre-Trainings** (CompoundPiece) oder **Hybrid-Suche (BM25+Decompounding + unveränderter Dense-Encoder)**, nicht manuelles Pre-Splitting vor einem eingefrorenen Dense-Modell. | Minixhofer et al. (2023, `arXiv:2305.14214`, *EMNLP 2023*); Chen et al. (2024, `arXiv:2402.03216`, *BGE-M3*) | **Hoch** (klare Architektur-Trennung: Decompounding nur im BM25-Pfad, Originaltext im Dense-Pfad) | **Kein Aufwand** (Vermeidung eines Anti-Patterns; ggf. A/B-Test) |
| **D3. Optimum-Werte für $k_1, b$ bei BM25F für kurze Chunks (60–450 Wörter) und Feldgewicht 2,0?** | **Für kurze Chunks sind niedrigere Werte ($k_1 \approx 0{,}9$, $b \approx 0{,}4$) Standard statt klassischer $1{,}2 / 0{,}75$. Feldgewicht 2,0 für Titel/Überschriften ist üblich, aber korpusabhängig (`ungeklärt` für spezifische Unternehmens-Chunks).** | Anserini/Pyserini-Standard für kurze Passagen (MS MARCO) ist **$k_1 = 0{,}9, b = 0{,}4$** statt $1{,}2 / 0{,}75$, da TF-Sättigung früher greift und Längenpenalisierung bei homogenen Chunks reduziert werden muss. BM25F-Feldgewichte von **2,0** für Titel/Überschriften ggü. 1,0 Body sind gängige Heuristik, aber Überschriftenpfade (Breadcrumbs) neigen bei tiefen Hierarchien zum Über-Boosten. | Robertson & Zaragoza (2009, *FnTIR*); Lin et al. (Anserini/Pyserini MS-MARCO-Standard, vielfach zitiert auf arXiv) | **Mittel–Hoch** ($k_1/b$ gut übertragbar; exaktes Feldgewicht 2,0 für Breadcrumb-Pfade muss empirisch kalibriert werden) | **Gering** (Konfigurationsparameter; Grid-Search-Experiment in 1 Tag) |
| **D4. Learned Sparse Retrieval (SPLADE-v3, SPLADE-doc, Efficient SPLADE, BGE-M3 sparse) auf CPU & Deutsch?** | **Als BM25-Ersatz auf CPU-only ungeeignet; als Ergänzung nur via BGE-M3-Lexical (falls BGE-M3 ohnehin als Dense-Encoder läuft) oder Inference-Free-LSR sinnvoll.** | **SPLADE-v3** (`arXiv:2403.06789`) erreicht >40 MRR@10 auf MS MARCO, aber Query-Encoding auf 1 CPU-Core kostet **~39–40 ms** (mit Optimierungen/BM25-Hybrid bis ~11 ms, `arXiv:2207.03834`), und Ingest erfordert einen vollen BERT-Forward-Pass pro Chunk. **BGE-M3 Sparse** (`arXiv:2402.03216`) erreicht auf **MIRACL-de nur 32,2–36,3 nDCG@10** (ggü. **56,8–62,1 Dense**), liefert die lexikalischen Gewichte aber *kostenlos* beim Dense-Forward-Pass mit. | Lassance et al. (2024, `arXiv:2403.06789`, *SPLADE-v3*); Lassance & Clinchant (2022, `arXiv:2207.03834`, *SIGIR '22*); Chen et al. (2024, `arXiv:2402.03216`, *BGE-M3*) | **Hoch** (Hardware-Limit Ryzen 5 3500U CPU-only macht separaten SPLADE-Encoder für Deutsch unattraktiv; BGE-M3-Sparse als „Free Lunch“ interessant) | **Mittel–Hoch** (für SPLADE-v3: kein offizielles deutsches Checkpoint + hoher CPU-Ingest; für BGE-M3-Sparse: gering, falls BGE-M3 bereits integriert) |
| **D5. Ist Block-Max WAND bei kleinen Indizes ($\le 10^6$ Postings/Term) gegenüber MaxScore oder exhaustiver Auswertung im Vorteil?** | **Bei $10^3\text{–}10^5$ Chunks (typische Zielgröße) bietet BMW meist kaum Vorteil oder ist langsamer als MaxScore/Exhaustive; ab $\sim 10^5\text{–}10^6$ mit langen Posting-Listen lohnt sich MaxScore/BMW.** | Über **90 % der Terme** in mittelgroßen Korpora haben <128 Postings (passen in 1 Block). Bei kurzen Listen übersteigt der Pivot- und Block-Metadaten-Overhead von BMW den Skipping-Gewinn. **MaxScore** und einfache **Exhaustive/SaaT-Scans** (v. a. RAM-resident mit SIMD) sind bei kleinen Indizes und Multi-Term-Queries oft schneller und haben kleineren Speicher-Footprint. | Ding & Suel (2011, *SIGIR*); Mallia et al. (2019, *PISA*, OSIRRC/SIGIR); Mackenzie et al. (2021–2023, *PISA/arXiv*) | **Hoch** (direkt relevant für die Rust-Engine mit $10^3\text{–}10^5$ Chunks im RAM/MMAP) | **Gering** (Ist-Stand hat bereits BMW; adaptiver Cutoff: Exhaustive für Listen < 1024 Postings, MaxScore/BMW darüber, < 1 Tag) |
| **D6. Robustheit von BM25 bei exakten Kennungen (Aktenzeichen, IBAN, Paragraphen, Produktnummern) & Tokenisierungs-Best-Practices?** | **BM25 ist Dense Retrieval bei exakten Kennungen massiv überlegen, scheitert aber bei Standard-Tokenizern an Trennzeichen/Sonderzeichen.** Best Practice: Pattern-/Regex-Tokenizer für atomare Kennungen + duale Indexierung (normalisiert + roh). | Standard-Analyzer zerlegen `§ 4 Abs. 2`, `DE89 3704 ...` oder `Az. 12 U 345/21` an Leerzeichen, Punkten, Schrägstrichen oder entfernen `§`. Zudem unterschätzt klassisches Log-IDF bei generischer Tokenisierung den „Identifier Tail“ (Radha & Goktas, `arXiv:2605.18561`, zeigen Verbesserungen durch $q$-Log-Odds). **Best Practice:** Dedizierte Regex-Extraktion vor dem Stemmer/Decompounder (IBAN ohne Leerzeichen als 1 Token, Paragraphen-Normalisierung `§4_abs2`, Aktenzeichen atomar + Teil-Tokens). | Radha & Goktas (`arXiv:2605.18561`, *nicht weiter extern verifiziertes Preprint*); Legal-IR-Studien (COLIEE / GerDaLIR) | **Sehr hoch** (Kernanforderung für deutsche Verträge, AGB, Rechnungen, Behörden-/Gerichtsdokumente) | **Gering–Mittel** (Regex-Pre-Tokenizer in Rust vor der Normalisierungs-/Decompounding-Pipeline, 2–3 Tage) |
| **D7. Deutsche/mehrsprachige Retrieval-Benchmarks & führende Embedding-Modelle <600M Parameter?** | **Kern-Benchmarks:** GermanQuAD/GermanDPR, MIRACL-de, mMARCO-de, GerDaLIR (Recht), MMTEB (DE-Subset). **Führende <600M-Modelle:** `bge-m3` (~567M, Apache 2.0), `jina-embeddings-v3` (570M, CC-BY-NC-4.0), `multilingual-e5-large` (~560M, MIT, aber 512-Token-Limit). | **GermanQuAD/DPR** (13.722 QA-Paare, `arXiv:2104.12741`), **GerDaLIR** (~123k Queries / 131k Urteile, NLLP/ACL), **MIRACL** (`arXiv:2210.09984`), **mMARCO** (`arXiv:2108.13897`), **MMTEB** (`arXiv:2502.13595`). Auf **MIRACL-de** erreicht **BGE-M3** ~56,8–62,1 nDCG@10 (Dense) bei 8192 Token Kontext und Apache-2.0-Lizenz; **jina-embeddings-v3** (`arXiv:2409.10173`) bietet Matryoshka-Dimensionen & Task-Adapter, aber restriktive NC-Lizenz. | Möller et al. (`arXiv:2104.12741`); Wrzalik & Krechel (2021, *NLLP*); Zhang et al. (`arXiv:2210.09984`); Bonifacio et al. (`arXiv:2108.13897`); Enevoldsen et al. (`arXiv:2502.13595`); Chen et al. (`arXiv:2402.03216`); Sturua et al. (`arXiv:2409.10173`); Wang et al. (`arXiv:2402.05672`) | **Sehr hoch** (direkte Auswahlhilfe für lokale CPU-Embedding-Evaluation & Benchmark-Suite) | **Gering** (Benchmark-Download & ONNX/Candle-Evaluation auf Zielhardware) |

---

### Block E: Chunking, Kontextkonstruktion und Token-Budget

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **E1. Optimale Chunkgröße & Chunking-Strategie** | **256–512 Token** (~200–350 dt. Wörter) sind der robuste Sweet Spot; Ist-Stand (Ziel 300, Max 450 Wörter) liegt exakt im Optimum. **Semantic Chunking lohnt sich nicht**; Propositions sind ohne LLM-Ingestion zu teuer. | **64–128 Token** optimal für Fakten-Lookup, **256–512 Token** für allgemeines QA, **512–1024 Token** für Multi-Hop/Synthese (Bhat et al., 2025). Semantic Chunking bringt keine konsistenten Gewinne gegenüber Fixed-Size/Recursive bei hohem Rechenaufwand (Qu et al., 2024). Propositions steigern Recall@5/20 und EM@K, erfordern aber LLM-Dekomposition pro Absatz (Chen et al., 2023). | `2505.21700`, `2410.13070`, `2312.06648`, `2406.00456`, `2406.17526` | **Hoch** (Struktur-Chunking mit Ziel 300 Wörtern direkt auf dt. Unternehmensdokumente und CPU übertragbar). | **Gering** (Ist-Stand beibehalten; ggf. max. 450 Wörter bei Fakten-Workloads auf 300–350 prüfen). |
| **E2. Contextual Retrieval vs. Überschriftenpfad** | **Überschriftenpfad beibehalten.** LLM-generierter Kontext reduziert Top-20-Fehler stark, ist aber für ≤ 10⁶ Chunks auf lokaler CPU (Ryzen 5 3500U) prohibitiv teuer. Direkte akademische Vergleiche „Überschriftenpfad vs. LLM-Präfix“ sind rar (**teilweise ungeklärt**). | Anthropic (2024): Contextual Embeddings + Contextual BM25 senken Top-20-Retrieval-Fehlerrate um **49 %** (5,7 % → 2,9 %), mit Reranking um **67 %** (→ 1,9 %); Kosten ~$1,02/Mio. Dok-Token mit Prompt-Caching (Cloud). Merola & Singh (2025): Contextual Retrieval schlägt Late Chunking bei Kohärenz/Qualität, erfordert aber drastisch mehr Rechen-/Token-Budget. | `2504.19754`, Anthropic (2024, Blog/Tech-Report) | **Mittel** (LLM-Präfix offline auf CPU-only bei 10⁶ Chunks nicht praktikabel; Überschriftenpfad + Dok-Titel als deterministische Präfixe sind der optimale lokale Ersatz). | **Hoch** (für LLM-Präfix auf CPU) / **Gering** (für erweiterten Metadaten-/Titel-Präfix). |
| **E3. Late Chunking (Deutsch, 512–8k, CPU)** | **Bedingt geeignet / ungeklärt für CPU-Budget.** Bringt deutliche nDCG@10-Gewinne bei langen Dokumenten ohne Training, erfordert aber zwingend 8k-Encoder (z. B. `jina-embeddings-v3`, multilingual/Deutsch). Auf 4C/8T-CPU steigt Attention-Aufwand quadratisch mit Sequenzlänge (8k vs. 512). | Günther et al. (2024): nDCG@10 steigt z. B. auf NFCorpus von **23,46 % auf 29,98 %** (Long-Context-Encoder bis 8.192 Token, Zero-Shot ohne Training). Merola & Singh (2025): deutlich effizienter als LLM-Contextual-Retrieval, aber qualitativ teils schwächer. Keine systematischen CPU-Latenz-Benchmarks für Deutsch auf Ryzen-Klasse publiziert. | `2409.04701`, `2504.19754` | **Niedrig bis Mittel** (nur sinnvoll, wenn bereits ein 8k-Multilingual-Encoder im Einsatz ist; bei 512-Token-Encodern kaum Nutzen). | **Mittel** (Encoder-Tausch + Token-Level-Pooling vor Mean-Pooling; hohe Ingestion-Latenz auf CPU). |
| **E4. MMR (λ), DPP, Submodular & Knapsack** | **Diversität ist belegt wirksam; Ist-Stand (MMR λ=0,7 + gieriges score/token_cost) ist praxisnah und theoretisch gut abgesichert.** Knapsack-Submodular-Formulierungen liefern $(1-1/e)$-Garantie; optimaler λ-Bereich liegt bei **0,5–0,7**. | MMR/FPS-Diversität erhöht Recall und QA-Qualität in RAG (2025). DL-MMR integriert Längen-Diversität bei geringerer Komplexität (2025). Relevant Information Gain ersetzt MMR-Heuristik probabilistisch (2024). Submodular-RAG (S-RAG) formuliert Kontextwahl als Knapsack-Submodular-Maximierung mit $(1-1/e)$-Approximation unter Token-Budget. | `2502.09017`, `2503.09249`, `2407.12101` | **Hoch** (MMR λ=0,7 + Greedy-Knapsack nach `score/token_cost` in Rust extrem schnell bei k=50). | **Gering** (Feintuning von λ ∈ [0,5; 0,8] und Vergleich mit Submodular-Coverage). |
| **E5. „Lost in the Middle“ bei 3–14B (32k+)** | **Phänomen gilt weiterhin**, besonders für kleine LLMs (3–14B) bei steigender Kontextfüllung („Context Rot“). **EdgesFirst (U-förmig)** ist bei Multi-Chunk-RAG sinnvoll, aber Effekt unter realem Retrieval-Rauschen geringer als in synthetischen Tests (**teilweise ungeklärt** vs. StableFirst). | Liu et al. (2023/2024): U-förmige Kurve (Primacy/Recency-Bias). Neuere Arbeiten (2024–2026) zeigen, dass 32k-Modelle (Llama-3, Qwen2.5) trotz langer nominaler Fenster bei vollerem Kontext unter Attention-Interferenz leiden; kleine Modelle sind überproportional betroffen. Reproduzierbarkeitsstudien zeigen jedoch, dass reales Retrieval-Rauschen den reinen Positionseffekt dämpft. | `2307.03172`, `2403.04797`, `2510.10276` | **Hoch** (U-förmige Sortierung kostet in Rust praktisch 0 ms; Trade-off mit KV-Cache-Trefferquote beachten). | **Gering** (bereits als Option `EdgesFirst` vs. `StableFirst` implementiert). |
| **E6. KV-Cache / Prefix-Caching auf CPU & Ordnung** | **Massiver Prefill-Speedup auf CPU (bis 8×–60× bei Cache-Hit).** Da Standard-Engines (llama.cpp) exaktes Prefix-Matching nutzen, ist **stabile, frequenz- oder präfixbaum-basierte Ordnung (`StableFirst`)** entscheidend für Trefferquoten. | **Prompt Cache** (2023): **8×** GPU- bis **60×** CPU-TTFT-Speedup. **CacheBlend** (2024/EuroSys 2025): **2,2×–3,3×** TTFT-Reduktion, **2,8×–5×** Durchsatz. **RAGCache** (2024): bis **4×** TTFT-Reduktion. **TurboRAG** (2024): bis **9,4×** (Ø **8,6×**) TTFT-Reduktion durch Offline-KV-Precompute. Cache-bewusste Sortierung (CacheWeaver/Prefix-Trie): **20–33 %** niedrigere Median-TTFT. | `2311.04934`, `2404.12457`, `2405.16444`, `2410.07590` | **Hoch** (für Prefix-Caching in llama.cpp via `StableFirst`/Frequenz-Sortierung; **Niedrig** für TurboRAG/CacheBlend wegen RAM-Bedarf bei 8–9,6 GB). | **Gering** (für `StableFirst`/Frequenz-Priorität) / **Hoch** (für CacheBlend-Fusion). |
| **E7. Extraktive Kompression ohne LLM auf CPU** | **Provence (DeBERTa-v3-Cross-Encoder)** und **RECOMP-extractive** sind ohne LLM-Aufruf auf CPU machbar. **~50 % Token-Reduktion** (Gate ≤ 70 % leicht erreichbar) ohne Qualitätsverlust; Provence vereint Reranking + Satz-Pruning in einem Pass. | **Provence** (ICLR 2025): **~50 %** Kompression ohne Qualitätsverlust (oft leichte Verbesserung durch Rauschentfernung), bis **2×** LLM-Speedup, vereinigt Reranker + Pruning (DeBERTa-v3). **RECOMP** (2023): bis **6 %** Restlänge (extreme Kompression) mit minimalem Verlust. **LongLLMLingua** (2023): **2×–6×** Kompression, **1,4×–2,6×** Latenz-Speedup, benötigt aber kleines LM. | `2501.16214`, `2310.04408`, `2310.06839`, `2412.12559` | **Mittel bis Hoch** (Provence/RECOMP-extractive via ONNX/Rust auf CPU möglich; Deutsch-Qualität von Provence/DeBERTa-v3 muss geprüft werden → **ungeklärt**). | **Mittel** (ONNX-Integration eines kleinen Cross-Encoders; deutlich besser als reine Term-Dichte-Heuristik). |
| **E8. Token-Schätzung `Zeichen / 3,6` für Deutsch** | **Gute Heuristik, aber tendenziell leicht zu optimistisch für kompositareiches Deutsch.** Je nach Tokenizer liegen dt. Texte oft bei **3,2–3,8 Zeichen/Token** (Fertility ~1,5–1,8 Token/Wort vs. ~1,2–1,3 im Englischen). **Exakte Abweichung pro Tokenizer auf Zielkorpus ungeklärt.** | Petrov et al. (2023): Tokenisierungs-Unfairness zwischen Sprachen. Ali et al. (2024): Englisch-zentrierte Tokenizer erhöhen Rechenaufwand (FLOPs/Wort) für Deutsch um bis zu **68 %**. Empirische Benchmarks (Llama-3 128k, Qwen2.5 151k, Mistral): Deutsch benötigt ~**1,5–1,8 Token/Wort** (~30–50 % mehr Token als Englisch); ein 128k-Fenster fasst ~74k–75k dt. Wörter statt ~106k engl. Wörter. | `2305.15425`, `2310.08754` | **Hoch** (konservativerer Divisor wie `3,2` oder direkte Rust-Tokenizer-Anbindung via `tokenizers` eliminiert Budget-Überschreitungen komplett). | **Gering** (Kalibrierung auf Zielkorpus oder Einbindung der echten Tokenizer-JSON in Rust in <1 Tag). |

---

### Block F: Graph-gestütztes Retrieval

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **F1. Query-Typen & kritische Re-Evaluationen** | **Graph-Verfahren schlagen starkes Hybrid-Retrieval fast nur bei Multi-Hop- und globalen Sensemaking-Fragen; bei Single-Hop-Faktenfragen verlieren sie häufig oder bringen keinen Vorteil.** Der Ist-Stand („Graph standardmäßig aus“) ist literaturkonform. | **HippoRAG** erreicht bis zu +20 % Recall@5 auf 2WikiMultiHopQA (75,7 % vs. 37,1 % ColBERTv2), verschlechtert aber einfache Faktenabfragen. **HippoRAG 2** behebt diesen Abfall durch tiefe Passage-Integration und erzielt ~+7 % F1 bei Multi-Hop-Tasks (MuSiQue R@5: 74,7 %, HotpotQA R@5: 96,3 %, 2WikiMQA R@5: 90,4 %). **GraphRAG-Bench** und **RAG vs. GraphRAG** zeigen: Bei Single-Hop-Faktenfragen gewinnt Vanilla/Hybrid-RAG (~60–64 %) gegen GraphRAG, da Graph-Traversierung Rauschen einführt; GraphRAG gewinnt erst bei Multi-Hop-Reasoning und globaler Synthese. | `2404.16130`, `2405.14831`, `2410.05779`, `2502.11371`, `2502.14802`, `2506.05690` | **Hoch** für die Architektur-Entscheidung (Opt-in / Query-Routing). **Mittel** für absolute Metriken, da Benchmarks überwiegend englischsprachig sind und selten gegen starkes BM25+Dense+Cross-Encoder-Reranking testen. | **Gering** (Bestätigung des Ist-Stands; ggf. späteres Query-Routing). |
| **F2. Kosten/Qualität kleiner LLMs vs. LLM-freie Extraktion** | **LLM-basierte Graph-Konstruktion (auch mit SLMs) ist auf 4C/8T CPU-only bei $10^6$ Chunks unwirtschaftlich; LLM-freie Verfahren (Dependency Parsing / NER / Tri-Graph) erreichen ~94 % der LLM-KG-Qualität bei Bruchteil der Kosten.** | **HippoRAG** kostet offline ~$15 und ~60 Min. (GPT-3.5) für nur $10^4$ Passagen (skaliert auf $10^6$ Chunks prohibitiv). **MiniRAG** senkt den Speicherbedarf auf 25 % und läuft mit SLMs (3B–4B), bleibt aber auf CPU-only langsam. **SAP Dependency-KG (`2507.03226`)** nutzt `spaCy` + POS/Dependency-Parsing ohne LLM und erreicht **94 % der LLM-KG-Leistung** (61,87 % vs. 65,83 % LLM-as-a-Judge). **E²GraphRAG** nutzt `spaCy` und erzielt bis zu **10× schnelleres Indexing** als GraphRAG. **LinearRAG** verzichtet komplett auf Relationsextraktion (Tri-Graph, 0 LLM-Tokens) und erreicht 63,70 % GPT-Acc auf 2WikiMQA (vs. 59,90 % HippoRAG). | `2405.14831`, `2501.06713`, `2505.24226`, `2507.03226`, `2510.10114` | **Sehr hoch.** Klassisches NLP (NER/Dependency-Parsing oder reine Entitäts-Kookkurrenz wie Tri-Graph) ist in Rust/ONNX CPU-only auf $10^6$ deutschen Chunks realistisch machbar; LLM-Extraktion nicht. | **Mittel** (Integration eines leichten deutschen NER/Regex/Phrase-Extraktors oder Tri-Graph-Builders in Rust). |
| **F3. PPR-Signal mit RRF kombinieren & Gewicht (0,35)** | **Ungeklärt (keine universelle empirische Konstante in der Literatur).** RRF (oder Weighted RRF, $k=60$) ist das bevorzugte Fusionsverfahren, weil PPR-Wahrscheinlichkeiten und Dense/BM25-Scores inkompatible Skalen haben. Das Gewicht `0,35` ist als konservativer Startwert plausibel, aber korpus- und query-abhängig. | In der Literatur dominieren zwei Muster: (1) **Weighted RRF** ($\sum w_m / (k + \text{rank}_m)$) zur skalenunabhängigen Fusion von BM25, Dense und PPR; (2) **Interne PPR-Gewichtung** wie in HippoRAG 2 (Passage-Knoten erhalten skalierte Reset-Wahrscheinlichkeiten aus Dense-Scores, Entitäts-Knoten aus Fakten-Matches). Ein universelles optimales RRF-Gewicht (wie 0,35) für PPR ist empirisch nicht belegt; bei Single-Hop-Queries schadet ein zu hohes PPR-Gewicht der Präzision. | `2502.14802` (PPR-Passage-Gewichtung); weitere PPR+RRF-Systeme (`LMEG-Doc`, `PhaseGraph`, `BRIDGE-Prop`) ohne einheitliche Konstante | **Mittel.** Mechanismus (Weighted RRF mit $k=60$) direkt übertragbar; konkretes Gewicht $w_{\text{PPR}}$ muss auf dem Zielkorpus kalibriert werden. | **Gering** (Grid-Search auf lokalem Eval-Set, siehe Abschnitt 3). |

---

### Block G: Agentengedächtnis, Zeit und Aktualität

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **G1. Korrekte Retrieval-Evaluation auf LoCoMo & LongMemEval (Granularität, BM25/Dense/Hybrid)** | **Session-Granularität schlägt Turn/Round-Granularität** bei reiner Retrieval-Evaluation deutlich. Auf LongMemEval (K=V, Table 9) erreicht BM25 Session **R@5 = 0,634 / R@10 = 0,710**, Contriever Session **R@5 = 0,723 / R@10 = 0,823**, Stella V5 1.5B Session **R@5 = 0,720 / R@10 = 0,794**; auf Round-Ebene fällt BM25 auf **R@5 = 0,472 / R@10 = 0,538** und Stella auf **R@5 = 0,660 / R@10 = 0,784**. Ein LoCoMo-Wert von **R@5 = 0,0045 / MRR = 0,0022** deutet stark auf ein **Evaluations-Artefakt** hin (z. B. Turn-ID-Mismatch `dia_id` vs. Chunk-ID, oder Pooling über alle Konversationen statt per-Conversation-Evaluation). | LongMemEval Table 9 (`2410.10813`): Session R@5 = 0,634 (BM25), 0,723 (Contriever), 0,720 (Stella); Round R@5 = 0,472 (BM25), 0,589 (Contriever), 0,660 (Stella). LoCoMo (`2402.17753`): ~32–35 Sessions, 300–600 Turns/Dialog; Gold-Evidenz liegt als `dia_id` pro Konversation vor. | `2410.10813`, `2402.17753` | **Hoch** (Evaluations-Harness direkt korrigierbar; Session/Dokument-Granularität entspricht Unternehmensdokumenten). | **Klein** (1–2 Tage Harness-Audit & Fix) |
| **G2. Umgang mit veralteten/widersprüchlichen Fakten in Gedächtnissystemen; explizites Ersetzen vs. zeitgewichtetes Ranking** | **Explizites Ersetzen / Invalidieren (Supersession) ist zeitgewichtetem Ranking für harte Fakten-Updates klar überlegen.** Reine Vektor-Suche (auch mit Recency-Boost) liefert weiterhin veraltete und aktuelle Versionen nebeneinander, was zu Widersprüchen/Halluzinationen führt. Moderne Systeme nutzen deterministische Invalidierung/Supersession (Zep/Graphiti: bi-temporale Kanten-Invalidierung; Mem0: `ADD`/`UPDATE`/`DELETE`/`NOOP`; MemGPT/Letta: Self-Editing `core_memory_replace`). Der Ist-Stand (`SUPERSEDES` vor Top-k ausblenden, aber historisch abrufbar) entspricht exakt dem Stand der Forschung (Graphiti/Zep). | Zep/Graphiti (`2501.13956`): **94,8 %** vs. 93,4 % (MemGPT) auf DMR; bis zu **+18,5 %** Accuracy und **−90 %** Latenz auf LongMemEval durch bi-temporale Kanten-Invalidierung ohne LLM-in-the-Loop beim Retrieval. Mem0 (`2504.19413`): **+26 %** rel. Verbesserung auf LoCoMo vs. OpenAI Memory, **−91 %** p95-Latenz (1,44 s vs. ~17 s Full-Context). | `2501.13956`, `2504.19413`, `2502.12110`, `2506.06326`, `2310.08560`, `2404.13501`, `2512.13564` | **Sehr hoch** (Bestätigt bestehendes `SUPERSEDES`-Design; LLM-Extraktions-Pipelines wie Mem0/A-Mem sind auf CPU-only zu schwer, aber deterministische Supersession auf Dokumentebene ist leichtgewichtig). | **Kein Umbau nötig** (Ist-Stand bestätigt; optional Konflikt-Metadaten ergänzen) |
| **G3. Bitemporale Modelle im Retrieval/KG & Evaluation von Stichtagsfragen** | **Bitemporale Modellierung (`valid_time` + `transaction_time`) ist der Goldstandard** für Stichtagsfragen („Was galt am 15.03.2024 gemäß Kenntnisstand vom 01.04.2024?“). Neben bi-temporalen KGs (Zep/Graphiti) kombinieren neuere Ansätze (T-GRAG, TG-RAG, MRAG/TempRAGEval) zeitgestempelte Kanten/Metadatenfilter mit zeitbewusstem Query-Routing (aktuell vs. historisch vs. zeitlos). Stichtagsfragen werden über Benchmarks wie **TimeQA** und **TempRAGEval** (zeitliche Perturbationen, historische vs. aktuelle Stichtage) evaluiert. | Zep/Graphiti (`2501.13956`): Duale Zeitachsen (`valid_time`, `ingestion_time`). MRAG/TempRAGEval (`2412.15540`), T-GRAG (`2508.01680`), TG-RAG (`2510.13590`): Explizite Modellierung zeitlicher Konflikte und zeitgestempelter Fakten-Versionen. Ist-Stand (`as_of` auf Commit-Achse + `valid_from`/`valid_to`) deckt bereits beide Achsen ab. | `2501.13956`, `2412.15540`, `2508.01680`, `2510.13590` | **Sehr hoch** (Bitemporales Schema existiert bereits in Rust; fehlend ist nur ein eigenes deutsches Stichtags-Goldset sowie ggf. leichtgewichtiges Query-Routing für implizite Stichtage). | **Mittel** (3–5 Tage für Stichtags-Eval-Suite + Regel-Parser für Datumsangaben) |
| **G4. Unbeantwortbare Fragen & Retrieval-Abstention (≥20 % Goldset ohne Antwort)** | **Statische Score-Schwellen versagen („Magnitude Mirage“); Zero-Cost-QPP auf der Score-Verteilung ist der richtige CPU-only-Ansatz.** Neural-Retriever vergeben oft hohe Ähnlichkeitsscores an semantisch nahe, aber faktisch falsche/unpassende Dokumente. Statt absoluter Score-Schwellen empfehlen aktuelle Arbeiten verteilungsbasierte QPP-Features (**Score-Gap** $s_1 - s_k$, Varianz, Dichte/LSMV) als leichtgewichtige Post-Retrieval-Sufficiency-Signale. Für das verworfene Abstention-Signal sollte eine **Re-Evaluation mit Verteilungs-QPP** erfolgen. | *The Magnitude Mirage* (`2609.15578`): Rohe Score-Schwellen kollabieren bei komplexen/logischen Fragen auf Zufallsniveau; Score-Verteilungs-QPP verbessert Abstention-AUROC um **bis zu +0,16** bei **0 ms Zusatz-Inferenzlatenz**. *Sufficient Context* (`2411.06037`) & *AbstentionBench* (`2506.09038`): Selbst Frontier-LLMs halluzinieren ohne explizites Sufficiency-Signal. | `2609.15578`, `2411.06037`, `2506.09038`, `2403.14403` | **Sehr hoch** (Score-Gap & Varianz über Top-k kosten in Rust < 0,1 ms CPU und 0 RAM; ideal für ≥20 % unanswerable Goldset). | **Klein** (2–3 Tage Implementierung + Kalibrierung auf Goldset) |
| **G5. Near-Duplicate-Erkennung (MinHash/SimHash) vs. semantische Deduplikation bei Vertragsversionen** | **Ungeklärt für Index-Level-Deduplikation bei Verträgen, aber klares Risiko bei blindem Löschen.** In Unternehmenskorpora mit fast identischen Vertragsversionen füllen Near-Duplicates das Top-k-Fenster und verdrängen diverse Evidenz („Recall-Diversity Dilemma“). **Aber:** Blindes MinHash-Löschen im Index ist bei Verträgen gefährlich, da eine 1-Wort-Änderung (z. B. Zahlungsziel, Haftungsgrenze) juristisch entscheidend ist. Besser als Index-Löschung: **explizite Versionierung (`SUPERSEDES`)** + **Post-Retrieval-Diversifizierung / Deduplikation** (z. B. MMR oder Gruppierung nach Dokument-Familie vor Top-k). | SemDeDup (`2303.09540`) zeigt Effizienzgewinne für Web-Scale-Training, nicht aber für juristische Vertragsversionen. Neuere RAG-Arbeiten (2025/2026) zeigen, dass Near-Duplicates im Top-k die Downstream-Qualität durch Kontext-Verdrängung senken, während reine Recall@k-Metriken künstlich aufgebläht werden. Empirische Zahlen speziell für deutsche Vertragsversionen im lokalen Hybrid-Index: **ungeklärt** (siehe Experimentplan). | `2303.09540` (sowie allgemeine RAG-Diversitäts-Literatur, spezifische Enterprise-Vertrags-Benchmarks: *nicht verifiziert*) | **Mittel** (MinHash-Konsolidierung zurecht verworfen für destruktives Löschen; Post-Retrieval-Gruppierung/MMR ist CPU-günstig und sicher). | **Klein–Mittel** (2–4 Tage Experiment mit Post-Retrieval-Gruppierung vs. MinHash-Flagging) |

---

### Block H: Storage-Engine, Konsistenz und Absturzsicherheit

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs / DOIs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **H1.** Crash-Konsistenz eingebetteter DBs & Dateisysteme (ALICE, fsyncgate, ext4/NTFS/APFS) | **Geklärt.** Dateisysteme weichen stark in ihren Persistenz- und Ordering-Garantien ab. Pflichtprotokoll: `write(tmp)` → `fsync(tmp)` → `rename(tmp, target)` → `fsync(parent_dir)`. Auf macOS/APFS ist `fcntl(F_FULLFSYNC)` statt `fsync` nötig; auf Windows/NTFS `FlushFileBuffers` (kein Verzeichnis-`fsync` im POSIX-Sinn, stattdessen Transaktions-/Journal-Semantik + Handle-Flush). Bei `fsync`-Fehler (`EIO`) **niemals** naiv wiederholen, sondern sofort abbrechen/read-only/panic. | ALICE fand **60 Crash-Vulnerabilities** in 11 produktiven Systemen (u. a. SQLite, LevelDB, LMDB, Git) über ext3/ext4/XFS/Btrfs (Pillai et al., OSDI 2014). Rebello et al. (USENIX ATC 2020) zeigten für ext4/XFS/Btrfs und 5 DBs (PostgreSQL, SQLite, LevelDB, LMDB, Redis), dass **keine** getestete Recovery-Strategie `fsync`-Fehler zuverlässig überlebt, da der Kernel nach `EIO` das Dirty-Bit im Page-Cache löscht und ein Retry fälschlich Erfolg meldet. | Pillai et al. (OSDI 2014, kein arXiv); Rebello et al. (USENIX ATC 2020 / ACM TOS, kein arXiv); Mohan et al. (`arXiv:1810.02904`, OSDI 2018) | **Hoch.** Direkt umsetzbar in der Rust-I/O-Schicht (`cfg(target_os)` für `F_FULLFSYNC`, `FlushFileBuffers`, `fsync(dir)` und fatal-on-EIO). | **Klein** (1–2 Tage) |
| **H2.** Torn-Write-Erkennung im WAL (Länge, CRC, Sync-Marker) & 3-stufiges WAL-Ende | **Geklärt.** Längen-Header + per-Record-CRC32 (oder kumulative Checksumme wie SQLite) ist Industriestandard. Die strikte Trennung zwischen **abgeschnittenem/torn Ende** (tolerierbar durch Tail-Truncation) und **Korruption in der Mitte** (Abbruch/Fehler) ist in der Literatur und in produktiven Engines (RocksDB, LevelDB, SQLite) fest etabliert. Unser 3-stufiges Modell (Torn/Ambiguous/Corrupt) mit CRC32C/AEAD je Frame entspricht bzw. übertrifft den Stand der Technik. | RocksDB unterscheidet explizit `kTolerateCorruptedTailRecords` (Tail-Truncation), `kPointInTimeRecovery` (Stopp vor Fehler) und `kAbsoluteConsistency` (Abbruch bei jedem CRC-Fehler). SQLite nutzt eine kumulative Checksumme über Header + Frames und stoppt beim ersten fehlerhaften Frame. LevelDB nutzt 32-KB-Blöcke mit Längenfeld + CRC32 je Record; Mid-Log-Korruption stoppt das Öffnen. | RocksDB WAL Recovery Modes (Dok.); SQLite WAL-Spezifikation; Pillai et al. (OSDI 2014) | **Hoch.** Ist-Stand ist bereits konform; entscheidend ist das deterministische Testen der Ambiguous/Corrupt-Pfade (siehe H8). | **Minimal** (Verifikation via Tests) |
| **H3.** Transaktionale Konsistenz zwischen Vektor-, Volltext- und KV-Index (MVCC-Zeitachse) | **Teilweise geklärt / teilweise ungeklärt.** Verteilte Systeme wie Milvus/Manu entkoppeln Indizes über einen Log-Broker mit periodischen **Time-Ticks** (Watermarks) und MVCC für Delta-Konsistenz. VBASE integriert Vektor- und relationale Indizes in PostgreSQL über *Relaxed Monotonicity*, erbt aber die MVCC-Sichtbarkeit der Host-RDBMS. Eine formale, auf **eingebettete Single-Node-Hybrid-Engines** zugeschnittene MVCC-Theorie über heterogene Indizes (Vektor + Volltext + KV) existiert in der Literatur bislang kaum; unsere einheitliche Sichtbarkeitstabelle (`ins_seq`, `ret_seq`) ist architektonisch sauber und deckt sich mit dem Epochen-/Versionierungs-Trend 2024–2025. | Manu/Milvus (`arXiv:2206.13843`, PVLDB 2022) nutzt WAL/Binlog als Backbone + Time-Ticks + MVCC für Time-Travel und skalierbare Konsistenz. VBASE (OSDI 2023) erzielt durch *Relaxed Monotonicity* in PostgreSQL bis zu **mehrere Größenordnungen Speedup** bei Hybrid-Queries gegenüber Top-K-Entkopplung. 2024–2025-Arbeiten (z. B. DEG, SIGMOD 2025) fokussieren auf Index-Topologie, nicht auf formale Multi-Index-ACID-Beweise. | Guo et al. (`arXiv:2206.13843`, PVLDB 2022); Zhang et al. (OSDI 2023, VBASE); Pan et al. (`arXiv:2310.11703`, Survey, nicht im Detail geprüft — siehe Literaturverzeichnis) | **Mittel.** Unsere `ins_seq`/`ret_seq`-Sichtbarkeitstabelle ist für Single-Writer + Snapshot-Isolation (FCW) bereits stärker als Manu's Delta-Konsistenz; offen ist v. a. die Speicher-/GC-Kopplung bei Graph-Indizes (HNSW). | **Mittel** (bei GC/Tombstone-Kopplung) |
| **H4.** Optimierungen für LSM-Range-Scans vs. B-Bäume (REMIX, SuRF, Rosetta, GRF, WiscKey) | **Geklärt.** Die 3,83×-Lücke bei `range_scan` vs. `redb` (B-Baum) entsteht typischerweise durch Multi-Way-Merge-Heap-Overhead über überlappende SSTables, fehlende Range-Filter bei leeren/kurzen Bereichen und sequenzielle Block-Dekodierung. **REMIX** eliminiert Schlüsselvergleiche beim Scan durch eine globale sortierte Sicht; **Range-Filter** (SuRF, Rosetta, Grafite, Oasis, Memento, GRF) prunen unnötige SSTables; **Key-Value-Separation** (WiscKey) hilft erst bei großen Values (>4 KB) und erfordert paralleles SSD-Prefetching. | **REMIX** (FAST 2021, `arXiv:2101.10375`): deutliche Reduktion von CPU- und Scan-Latenz durch vergleichsfreie Scans. **GRF** (SIGMOD 2024, DOI `10.1145/3654944`): reduziert Filter-Probes auf **1 Probe** pro Query via Shape Encoding. **Memento Filter** (`arXiv:2408.05625`, 2024): verdoppelt Range-Query-Durchsatz in WiredTiger bei 50 % leeren Queries. **WiscKey** (FAST 2016): bis zu **8,4× höherer Durchsatz** als LevelDB bei großen Values (>4 KB), aber bei kleinen Values oft langsamer als gepackte SSTs. | Zhong et al. (`arXiv:2101.10375`, FAST 2021); Zhang et al. (SIGMOD 2018, SuRF); Luo et al. (SIGMOD 2020, Rosetta); Wang et al. (SIGMOD 2024, GRF); Costa et al. (`arXiv:2311.15380`, Grafite); `arXiv:2408.05625` (Memento); Lu et al. (FAST 2016, WiscKey) | **Hoch.** Für unsere Engine sind Prefix-/Range-Filter (z. B. Grafite/Memento) und reduzierte L0-Überlappung bzw. REMIX-ähnliche Cursor-Optimierungen direkt relevant; WiscKey lohnt nur für große Payloads (z. B. Vektoren/Dokumente). | **Mittel bis Hoch** (Range-Filter: 1–2 Wochen; REMIX: 3–4 Wochen) |
| **H5.** Compaction-Trigger & Ratio-Schwellen bei vielen Löschungen/Tombstones (Lethe, GLORAN) | **Teilweise geklärt / Schwellenwert workload-abhängig (ungeklärt).** Klassische größenbasierte Compaction lässt Tombstones unbegrenzt lange liegen (hohe Space- & Read-Amplification). **Lethe/FADE** führt altersbasierte TTL-Trigger je Level ($D_{th}$) und Tombstone-Dichte-Trigger (TSD/TSA) ein. Bei Range-Deletes verschlechtern lokale Range-Tombstones Punktzugriffe drastisch (**GLORAN**, 2025). Eine universelle Konstante (wie unsere **30 % retirierten Slots**) ist nicht allgemein optimal, sondern bildet einen Trade-off zwischen Write-Amplification (WA) und Space-/Read-Amplification (SA/RA). | **Lethe** (`arXiv:2006.04777`, SIGMOD 2020): garantierte maximale Delete-Persistenzlatenz $D_{th}$ bei moderatem WA-Anstieg. **GLORAN** (`arXiv:2511.06061`, 2025): selbst bei nur **1 % Range-Delete-Anteil** steigt die Punktzugriffs-Latenz in Standard-LSMs um **>30 %** wegen lokaler Range-Tombstone-Blöcke. | Sarkar et al. (`arXiv:2006.04777`, SIGMOD 2020); Wang et al. (`arXiv:2511.06061`, 2025) | **Hoch.** Unser 30%-Schwellenwert für 2-Phasen-Compaction ist ein sinnvoller Startpunkt, sollte aber um einen **Alters-/Tombstone-Dichte-Trigger** ergänzt und empirisch gegen WA/RA kalibriert werden. | **Klein bis Mittel** (3–5 Tage) |
| **H6.** SIEVE vs. LRU, S3-FIFO und CLOCK für Block- und Posting-Caches bei kleinen Cache-Größen | **Geklärt (mit Vorbehalt für Posting-Listen-Scans).** **SIEVE** (NSDI 2024) und **S3-FIFO** (SOSP 2023) schlagen LRU und CLOCK sowohl bei der Miss-Ratio als auch beim Multi-Thread-Durchsatz deutlich — insbesondere bei **kleinen Cache-Größen**, da *Quick Demotion* One-Hit-Wonder (z. B. aus Compaction oder Range-Scans) schnell verwirft. Unser Einsatz von SIEVE ist somit sehr gut begründet; S3-FIFO bietet bei extrem scan-lastigen Workloads durch die separate Small-Queue teilweise noch stärkere Scan-Resistenz. | **SIEVE** (NSDI 2024, `arXiv:2404.16219` bzw. NSDI-Proceedings): getestet auf **1.559 Traces**; bis zu **63,2 % niedrigere Miss-Ratio als ARC**, besser als 9 SOTA-Algorithmen auf **>45 %** der Traces (nächstbester: 15 %); **2× Durchsatz** vs. optimiertem 16-Thread-LRU; <20 LoC Integration. **S3-FIFO** (SOSP 2023, DOI `10.1145/3600006.3613147`): getestet auf **~6.600 Traces**; bis zu **6× Durchsatz** vs. LRU bei 16 Threads. | Zhang et al. (NSDI 2024, SIEVE); Yang et al. (SOSP 2023, S3-FIFO) | **Sehr hoch.** SIEVE ist bereits im Einsatz und ideal für 4C/8T (lock-freier Hit-Path). Vergleich SIEVE vs. S3-FIFO auf unseren eigenen Block-/Posting-Traces sinnvoll (siehe Abschnitt 3). | **Klein** (Benchmark: 1–2 Tage; S3-FIFO-Prototyp: 2–3 Tage) |
| **H7.** Write-Stalling & Admission Control für Query-p99 ≤ 2× Leerlauf während Compaction (SILK, ADOC, vLSM) | **Geklärt (Architekturprinzip), Parametrierung hardwareabhängig (ungeklärt).** Harte Write-Stalls (L0-Limit) zerstören p99-Latenzen. Stand der Technik sind: (1) **I/O-Bandbreiten-Scheduler mit Preemption** (**SILK**), der Hintergrund-Compaction bei Client-Last drosselt/pausiert und L0→L1 priorisiert; (2) **dynamische Dataflow-Harmonisierung** (**ADOC**) von Thread-Anzahl und Batch-Größe; (3) **verkürzte Compaction-Ketten** (**vLSM**) mit kleineren, overlap-bewussten SSTs. | **SILK** (USENIX ATC 2019, Best Paper): bis zu **2 Größenordnungen niedrigere p99-Latenz** als Standard-RocksDB ohne Durchsatzverlust. **ADOC** (USENIX FAST 2023): reduziert Write-Stall-Dauer um bis zu **87,9 %**, steigert Durchsatz um bis zu **322,8 %**. **vLSM** (`arXiv:2407.15581`, 2024): bis zu **4,8× bessere p99-Write-Latenz** und **60 % weniger kumulative Write-Stalls**. | Balmau et al. (USENIX ATC 2019, SILK); Yu et al. (USENIX FAST 2023, ADOC); Xanthakis et al. (`arXiv:2407.15581`, 2024, vLSM) | **Hoch.** Auf Ryzen 5 3500U (4C/8T) mit SATA/NVMe SSD ist ein token-bucket-basierter I/O-Rate-Limiter + Compaction-Preemption (SILK-Prinzip) der wichtigste Hebel für p99 ≤ 2× Leerlauf. | **Mittel** (1–2 Wochen) |
| **H8.** Deterministische Simulation (DST), Fault Injection & Rust-Concurrency Model Checking | **Geklärt.** Für Rust-Storage-Engines hat sich ein 3-Schichten-Teststack etabliert: (1) **Loom / Shuttle** für Nebenläufigkeit (Atomics, Lock-free-Caches, Snapshot-Table); (2) **FoundationDB-artiges DST** (virtuelle Uhr, deterministischer RNG, abstrahiertes VFS mit Torn-Write/Crash/EIO-Injektion, z. B. inspiriert von **Turmoil**); (3) **Bounded Black-Box Crash Testing** (**CrashMonkey / ACE**) auf echten Linux-Dateisystemen (ext4/XFS/Btrfs). | **CrashMonkey / ACE** (`arXiv:1810.02904`, OSDI 2018): reproduzierte **24 von 26** historischen Linux-FS-Bugs und fand **10 neue Bugs** (u. a. in ext4, btrfs, F2FS sowie im formal verifizierten FSCQ) mit Workloads von **≤3 FS-Operationen**. **FoundationDB** (SIGMOD 2021, DOI `10.1145/3448016.3457559`): vollständige Cluster-Simulation in einem Single-Thread-Discrete-Event-Simulator mit deterministischem Seed-Replay. | Zhou et al. (SIGMOD 2021, FoundationDB); Mohan et al. (`arXiv:1810.02904`, OSDI 2018, CrashMonkey); Tokio `loom`, AWS `shuttle`, Tokio `turmoil` | **Sehr hoch.** Da unsere Engine in Rust geschrieben ist und einen Single-Writer hat, lässt sich ein VFS-Trait mit Crash-/Torn-Write-/EIO-Injektion + Seed-Replay extrem effizient umsetzen. | **Mittel** (1–2 Wochen für VFS-DST + Loom-Suite) |

---

### Block I: Löschen, Privatsphäre und Informationslecks

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **I1. Sicheres Löschen auf SSDs (FTL, Over-Provisioning, TRIM) & LSM-Strukturen; wann ist Krypto-Shredding überlegen?** | **Weitgehend geklärt.** Einzeldatei-Überschreiben (G3) scheitert auf SSDs wegen FTL-Out-of-Place-Writes und Over-Provisioning; TRIM garantiert kein sofortiges physisches Löschen. In LSM-Trees bleiben Tombstones bis zur Compaction liegen (unbegrenzte Löschlatenz). Krypto-Shredding (Per-Document/Per-Epoch-Keys) ist physisch überlegen, sobald FTL/CoW/Backups im Spiel sind – vorausgesetzt, die Schlüssel-Metadaten selbst werden sicher rotiert/gelöscht. | • Wei et al. (FAST '11): Einzeldatei-Sanitization auf SSDs **scheitert vollständig**; Full-Disk-Overwrite (2×) meist wirksam, aber ohne 100%-Garantie.<br>• Sarkar et al. (*Lethe*, SIGMOD '20): Delete-aware Compaction begrenzt Löschlatenz strikt, steigert Read-Throughput um **1,17×–1,4×** und senkt Space-Amplification um **2,1×–9,8×**.<br>• Chakraborttii et al. (*Ghost Vectors*, 2026): Soft-Deletes in HNSW-Dateien bleiben auf Disk rekonstruierbar; **Epoch Key Rotation** schließt diese Lücke. | `FAST '11` (Wei et al.), `IEEE S&P '13` (Reardon et al., DOI: 10.1109/SP.2013.28), `SIGMOD '20` (Sarkar et al., *Lethe*), `arXiv:2606.18497` | **Hoch.** Bestätigt explizit die Grenzen von G3 auf SSD/ext4/APFS/NTFS. Für strikte DSGVO-Art.-17-Nachweisbarkeit bei Disk-Forensik ist Krypto-Shredding (Epoch-Keys) die einzige zuverlässige Software-Garantie. | **Mittel–Hoch** (für Epoch-Key-Rotation/Per-Chunk-Keys) bzw. **Niedrig** (wenn SSD-Reste wie im Ist-Stand explizit außerhalb des Threat-Models bleiben). |
| **I2. Wie viel Information leaken Embeddings (Inversion, MIA)? Reichen Vektoren nach Textlöschung zur Rekonstruktion?** | **Geklärt (kritisches Risiko).** Dense Embeddings sind **nicht** einweg-anonym. Gespeicherte Vektoren allein reichen nach dem Löschen des Klartexts aus, um Inhalte (inkl. PII) nahezu exakt zu rekonstruieren. Zudem ermöglichen Vektordatenbanken Membership-Inference-Angriffe (MIA) über Ähnlichkeits-Scores. | • Morris et al. (*Vec2Text*, EMNLP '23): Iteratives Re-Embedding rekonstruiert **92 %** von 32-Token-Texten **exakt** sowie vollständige Namen aus klinischen Notizen.<br>• Chakraborttii et al. (*Ghost Vectors*, 2026): Soft-gelöschte Vektoren in HNSW-Indizes (`index.bin`) lassen sich per Vec2Text wiederherstellen.<br>• Anderson et al. (2024) & Choi et al. (EMNLP '25 Findings): Black-Box/Gray-Box-MIAs gegen RAG-Vektorstores erfolgreich; Detect-and-Hide erkennt anomale Single-Document-Similarity-Queries. | `arXiv:2310.06816`, `arXiv:2405.20446`, `arXiv:2505.22061`, `arXiv:2606.18497` | **Sehr hoch.** Da die lokale Engine Embeddings speichert, müssen bei `erase` (G1/G3) zwingend auch alle Vektor- und HNSW-Graph-Artefakte physisch entfernt/neu geschrieben werden – Soft-Deletes reichen nicht. | **Niedrig–Mittel** (Hard-Delete/Rebuild der Vektorsegmente bei `erase`; ggf. Query-Anomaly-Detection bei Multi-User-Betrieb). |
| **I3. Seitenkanäle in ACL-gefilterten / mandantengetrennten Indizes (BM25 df/N, Latenz, Ränge)?** | **Geklärt (reales Risiko bei Post-Filtering & globalen Statistiken).** Globale BM25-Statistiken (`df`, `N`, `IDF`), Post-Filtering-Latenzen und Rangverschiebungen leaken nachweislich Existenz und sogar Klartext-Fragmente unzugänglicher Dokumente. | • *Plaintext Recovery Against Post-Filtering Access Control* (USENIX Security / 2026): Scoring- und Prefix-Expansion-Seitenkanäle (BM25/TF-IDF) bei Document-Level-Security (DLS) ermöglichen **vollständige Klartext-Rekonstruktion** von Termen und $n$-Grammen aus unautorisierten Dokumenten.<br>• Burnat (2026): Multi-Tenant-RAG mit DP-Noise verliert bei $k$ kolludierenden Accounts $\Theta(\sqrt{k}\,\varepsilon_{\text{acc}})$ Privacy-Budget.<br>• Sun et al. (*SpliceLeak*, 2026): Shared Non-Prefix KV-Caches in Multi-Tenant-RAG leaken Prompt-Längen und Tokens über Timing („Step-Wave“). | `arXiv:2608.11730` (bzw. `arXiv:2608.12515` – genaue ID siehe Vertiefung), `arXiv:2605.19847`, `arXiv:2606.21842` | **Mittel–Hoch.** Relevant, sobald mehrere Mandanten/ACL-Rollen denselben Index teilen. Im reinen Single-User-Lokalbetrieb gering; bei mandantenfähigem Einsatz sind Pre-Filtering und mandantenspezifische BM25-Statistiken Pflicht. | **Mittel** (Pre-Filtering + isolierte `df`/`N`-Statistiken pro Tenant/ACL-Scope; KV-Cache nicht über Mandanten teilen). |
| **I4. Recall & Präzision regelbasierter PII-Erkennung (IBAN, Luhn, dt. Steuer-ID) vs. ML für deutsche Texte?** | **Teilweise geklärt / domänenspezifisch ungeklärt.** Für strukturierte PII (IBAN Mod-97, Luhn, dt. Steuer-ID Mod-11) erreichen Regex+Prüfziffern nahezu **100 % Präzision** und sehr hohen Recall, aber **~0 % Recall** auf unstrukturierten PII (Namen, Adressen). Reine englisch-zentrierte ML-Modelle verlieren **40–60 %** auf nicht-englischen Texten; hybride Pipelines (Regex+Checksum + deutsches/multilinguales NER) sind State of the Art. Exakte Benchmarks für reale deutsche Unternehmensdokumente auf CPU-only sind jedoch **ungeklärt**. | • Strukturierte IDs: Regex + Checksum (ISO 7064 Mod-97, Mod-11) liefern nahezu 100 % Precision auf validen Treffern.<br>• Unadaptierte ML-Modelle auf Nicht-Englisch: **40–60 %** Leakage; Out-of-the-Box-Span-F1 auf heterogenen Benchmarks schwankt stark (**~0,60–0,85**).<br>• Neue mehrsprachige Benchmarks (2026): *REDACT* (25 Sprachen inkl. DE, 13.427 Records, 51 Typen), *PIIBench* (48 Typen), *PII-TRACE* (13 Sprachen, Multi-Turn). | `REDACT` (arXiv 2026, ID nicht verifiziert), `PIIBench` (arXiv 2026, ID nicht verifiziert), `GLiNER2-PII` / `RECAP` (arXiv 2025/2026, IDs nicht verifiziert) | **Hoch.** Für die Rust-Engine (CPU-only) ist ein zweistufiger Ansatz ideal: deterministische Rust-Regex+Prüfziffern (IBAN, Steuer-ID, Luhn) als Basis + optionales leichtgewichtiges deutsches NER-Modell (z. B. quantisiertes ONNX/GLiNER) für Namen/Adressen. | **Niedrig** (Regelwerk in Rust) bis **Mittel** (Evaluation & Integration eines CPU-fähigen deutschen NER-Modells). |
| **I5. Machine Unlearning für Retrieval-/RAG-Systeme (gelernte Indizes, Fusionsgewichte)?** | **Teilweise geklärt / für Fusionsgewichte ungeklärt.** RAG-basiertes Unlearning (Löschen/Anpassen der externen Wissensbasis) gilt als leichtgewichtige Alternative zum Gewichts-Unlearning. Für gelernte Datenbank-Indizes (Learned Indexes) gibt es erste experimentelle Analysen. Zu **Unlearning in kalibrierten Fusionsgewichten** (z. B. BM25+Dense RRF/Linear-Kalibrierung) existiert bislang **keine** etablierte Literatur (**ungeklärt**). | • *When Machine Unlearning Meets RAG* (IEEE TDSC / 2024): Constrained Optimization auf externer Wissensbasis ermöglicht Sample- und Concept-Unlearning auch für Closed-Source-LLMs ohne Gewichtsänderung.<br>• *Ghost Vectors* (2026): Zeigt, dass RAG-Unlearning scheitert, wenn HNSW-Indizes nur soft-deleten.<br>• *Machine Unlearning in Learned Databases* (2023/2024): Erste systematische Analyse von Lösch-Blindspots in Learned Indexes / AQP. | `arXiv:2410.15267`, `arXiv:2606.18497` | **Hoch.** In einer nicht-parametrischen Retrieval-Engine (BM25 + Dense + fixe/kalibrierte Fusionsgewichte) ist exaktes Hard-Delete der Dokumente + Embeddings + Index-Rebuild wirksamer als approximatives Unlearning. Kalibrierte globale Fusionsgewichte (wenige Skalare) haben vernachlässigbare Memorisierungs-Kapazität, sollten aber bei vollständiger Mandanten-Löschung verifiziert werden. | **Niedrig** (Hard-Delete/Compaction) bzw. **Niedrig** (Experiment zur Sensitivität kalibrierter Fusionsgewichte). |

---

### Block J: Sicherheit von RAG

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **J1.** Wirksamkeit von Spotlighting, Datamarking und zufälligen Delimitern gegen indirekte Prompt Injection | **Teilweise wirksam (Defense-in-Depth, kein vollständiger Schutz).** Zufällige Delimiter (Ist-Stand) halbieren die ASR, bleiben aber gegen adaptive Angreifer umgehbar. **Datamarking** senkt die ASR auf **$< 3\%$** (teilw. $< 2\%$) bei minimalem Qualitätsverlust; **Encoding** (Base64) drückt die ASR nahe **$0\%$**, überfordert aber kleinere Modelle. Wirklicher Schutz gegen starke/optimierte Angriffe erfordert modellseitige Trennung (**StruQ**: ASR $\approx 0\%$ gegen nicht-optimierte Angriffe; **SecAlign**: $>4\times$ niedrigere ASR als StruQ, $< 10\text{–}15\%$ selbst gegen GCG; **Instruction Hierarchy**: System $>$ User $>$ Data). | Spotlighting (Hines et al. 2024): Baseline-ASR $> 50\%$; Delimiting halbiert ASR; Datamarking $\le 3\%$ (Summarization) bei kaum NLP-Degradation; Base64 $\approx 0\%$ (nur für starke LLMs wie GPT-4). StruQ (Chen et al. 2024/2025): nicht-optimierte ASR $\approx 0\%$. SecAlign (Chen et al. 2024/2025): $>4\times$ Reduktion ggü. StruQ bei GCG-Angriffen. | `arXiv:2403.14720` (Spotlighting), `arXiv:2402.06363` (StruQ), `arXiv:2410.05451` (SecAlign), `arXiv:2404.13208` (Instruction Hierarchy), `arXiv:2312.14197` (BIPIA) | **Hoch (Datamarking)** für die Rust-Engine: triviale String-Transformation im Prompt-Builder ohne CPU-Last. **Niedrig (StruQ/SecAlign)** für die Engine selbst, da diese vom nachgeschalteten LLM abhängen (Modellwahl, kein Engine-Feature). | **Gering** für Datamarking (Stunden in Rust); **nicht in Engine lösbar** für StruQ/SecAlign/IH (Abhängigkeit vom Generator-LLM). |
| **J2.** Corpus-Poisoning auf Hybrid-Retrieval: Ist Hybrid robuster als reines Dense Retrieval? Welche Abwehr ist auf Retrieval-Ebene billig? | **Ja, Hybrid (BM25 + Dense) ist deutlich robuster als reines Dense Retrieval**, aber kein vollständiger Schutz gegen Joint-Sparse+Dense-Angriffe. Reines Dense Retrieval ist extrem verwundbar: **5 vergiftete Texte** genügen für **90–97% ASR** (PoisonedRAG), ~10 Passagen (~0,04% des Korpus) für **98,2% Retrieval-Erfolg** (BadRAG). Hybrid-Retrieval ($\alpha \le 0{,}5$) bricht rein gradientenbasierte Dense-Angriffe stark auf. **Billige Retrieval-Abwehr:** (1) Hybrid-Fusion mit ausreichendem BM25-Gewicht, (2) Deduplizierung / Embedding-Clustering (wie TrustRAG Stage 1: K-Means auf Top-$k$-Embeddings), (3) Quellen-Diversität / Chunk-Provenance. *Hinweis: Konkrete ASR-Zahlen für deutschsprachige Hybrid-RAG-Korpora sind **ungeklärt**.* | PoisonedRAG: 5 vergiftete Texte in Millionen-Korpus $\rightarrow$ **90–97% ASR** (97% auf NQ mit GPT-4). BadRAG: ~10 Passagen (0,04% Korpus) $\rightarrow$ **98,2% Retrieval-Erfolg**, bis **72% negative/manipulierte Antworten**. Zhong et al. (EMNLP 2023): 50 adversariale Passagen täuschen **$>94\%$** der Fragen out-of-domain. Hybrid-Retrieval (BM25 + Dense, $\alpha \le 0{,}5$): neutralisiert rein dichte Gradienten-Angriffe weitgehend; Joint-Optimierung drückt ASR dennoch auf ~20–44% (erhöht Angreiferkosten erheblich). | `arXiv:2402.07867` (PoisonedRAG), `arXiv:2406.00083` (BadRAG), `arXiv:2501.00879` (TrustRAG), `arXiv:2405.15556` (RobustRAG), Zhong et al. (EMNLP 2023, arXiv-ID nicht verifiziert) | **Sehr hoch:** Die Rust-Engine nutzt bereits lokales Hybrid-Retrieval. BM25-Gewichtung, Top-$k$-Embedding-Clustering (K-Means auf $k \le 20$ Vektoren kostet $< 1\text{ ms}$ auf Ryzen 5 3500U) und Ingest-Deduplizierung sind direkt auf CPU umsetzbar. | **Gering bis Mittel:** Hybrid-Gewichtung & Provenance-Limits (Tage); Top-$k$-K-Means-Outlier-Check in Rust (1–2 Wochen). RobustRAG (Isolate-then-Aggregate) wäre dagegen **teuer** (vielfache LLM-Aufrufe). |
| **J3.** Erkennungsleistung leichtgewichtiger Detektoren für Prompt Injections in Dokumenten & Falsch-Positiv-Raten (FPR) bei Unternehmenstexten | **Hohe Over-Defense / problematische FPR bei Standard-Encodern.** Leichtgewichtige DeBERTa-Klassifikatoren (z. B. Protect AI v2, Meta Prompt Guard) erreichen auf kuratierten Benchmarks $>99\%$ Accuracy, leiden aber massiv unter **Trigger-Word-Bias** (z. B. „ignore“, „system“, „cancel“): Auf Hard-Benign-Texten (**NotInject**) fällt die Accuracy auf **~60%** (FPR teils **1% bis $>50\%$** je nach Schwelle/Domäne). Für **deutschsprachige Unternehmensdokumente** (Verträge, IT-Dokus, Arbeitsanweisungen mit Imperativen) fehlen belastbare Benchmarks (**ungeklärt**). Bessere Alternativen: **PIGuard/InjecGuard** (MOF-Training gegen Over-Defense) oder **DataSentinel** (FPR $\le 1\%$, FNR $< 7\%$, erfordert aber fine-getuntes LLM). | NotInject / InjecGuard / PIGuard (`arXiv:2410.22770`): 339 Trigger-reiche benigne Samples $\rightarrow$ SOTA-Guardrails stürzen auf **~60% Accuracy** ab. Independent Evals für DeBERTa-Detektoren: FPR zwischen **1% und $>50\%$** auf realen/benignen Texten. DataSentinel (`arXiv:2504.11358`): **FPR $\approx 0$ ($\le 1\%$)**, **FNR $< 7\%$** gegen heuristische & adaptive Angriffe. | `arXiv:2410.22770` (InjecGuard / PIGuard / NotInject), `arXiv:2504.11358` (DataSentinel), `arXiv:2312.14197` (BIPIA) | **Eingeschränkt:** DataSentinel (LLM-basiert) ist auf Ryzen 5 3500U (CPU-only) für $10^6$ Chunks zu langsam. Ein kleiner DeBERTa/ONNX-Encoder beim Ingest wäre machbar, aber bei deutschen Unternehmenstexten droht hohe FPR durch Imperative („Bitte ignorieren Sie Feld X...“). Der aktuelle Ist-Stand (heuristisches `taint: suspicious` + opt-in Ausschluss) ist pragmatisch, muss aber empirisch gegen deutsche Hard-Benign-Texte kalibriert werden. | **Mittel** für Evaluation/Kalibrierung der Heuristik & optionalem ONNX-DeBERTa/PIGuard-Filter beim Ingest (1–2 Wochen). **Hoch/Ungeeignet** für LLM-basierte Detektoren (DataSentinel) auf lokaler CPU. |

---

### Block K: Evaluation und Messmethodik

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen (arXiv-IDs) | Übertragbarkeit | Aufwand |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **K1. Power-Analyse für ΔnDCG@10 = 0,02 & Kriterium „+0,02 auf zwei Goldsets“** | **Geklärt (mit Vorbehalt bei kleinem Korpus):** Für ΔnDCG@10 = 0,02 bei Power 0,80 und α = 0,05 sind je nach Query-Varianz (σ_diff ≈ 0,10–0,18) typischerweise **200–600+ Queries** nötig. **50 Queries (Ist-Stand) und 60 Queries (Code-Repo) sind stark unterpowert** für Δ = 0,02. Das Kriterium „+0,02 auf zwei Goldsets“ ist als rein punktschätzender Schwellenwert statistisch nicht haltbar; es muss durch gepaarte Tests (Paired Bootstrap / Randomization Test) + Konfidenzintervalle ergänzt werden. | Sakai (2016) zeigt, dass klassische 50-Topic-TREC-Sets für kleine Effekte (Δ = 0,02) massiv unterpowert sind (> 100–200 Topics nötig). Urbano et al. (2019, > 500 Mio. simulierte p-Werte) und Ihemelandu & Ekstrand (2023) belegen, dass Paired t-Test, Paired Bootstrap und Randomization Test die Typ-I-Fehlerrate stabil halten, während Wilcoxon/Sign-Test bei wachsendem n erhöhte Typ-I-Fehler zeigen. | `arXiv:2305.02461` (SIGIR '23), Sakai (SIGIR '16 / IRJ '16, ohne arXiv-ID), Urbano et al. (SIGIR '19, ohne arXiv-ID), Smucker et al. (CIKM '07, ohne arXiv-ID) | **Hoch** (direkt auf lokale Rust-Eval-Pipeline übertragbar; Varianz σ_diff muss auf dem eigenen Unternehmenskorpus gemessen werden) | **Niedrig** (Bootstrap/Permutation-Test in Rust/Python in < 1 Tag implementierbar) |
| **K2. Zuverlässigkeit synthetischer Queries & LLM-as-Judge (inkl. Deutsch & Dense-Bias)** | **Teilweise geklärt / Deutsch: ungeklärt:** LLM-as-Judge (z. B. GPT-4o / UMBRELA) erreicht auf **System-Ranking-Ebene** sehr hohe Korrelation mit Menschen (Kendall’s τ ≈ 0,82–0,89), aber auf **Paar-Ebene** nur faire bis moderate Übereinstimmung (Cohen’s κ ≈ 0,32–0,53). Es besteht ein nachgewiesener **Bias zugunsten von Dense/LLM-Rankern** (und gegen BM25) sowie Overrating-, Positions- und Längen-Bias. Für **deutschsprachige Unternehmensdokumente** gibt es bislang kaum belastbare IR-Judge-Benchmarks. | Upadhyay et al. (2024, TREC 2024 RAG, 77 Runs): System-Ranking Kendall’s τ ≥ 0,87–0,89, Paar-Level κ ≈ 0,32–0,53; Menschen urteilen strenger als UMBRELA. Rahmani et al. (2024): Vollsynthetische Test-Collections erreichen τ ≈ 0,82–0,86, zeigen aber Self-Enhancement-/Modell-Bias zugunsten LLM-naher Ranker. Thakur et al. (2025, TREC 2024 RAG): bis zu 72 % Übereinstimmung Mensch vs. GPT-4o bei Support-Evaluation. | `arXiv:2405.07767` (SIGIR '24), `arXiv:2408.08896` (SIGIR '24 Workshop), `arXiv:2406.06519`, `arXiv:2411.08275`, `arXiv:2504.15205`, `arXiv:2309.10621` | **Mittel** (Englisch gut belegt; Übertragbarkeit auf deutsche Komposita/Fachsprache und 20 % unbeantwortbare Fragen muss lokal validiert werden) | **Mittel** (Human-Audit-Stichprobe von 50–100 dt. Queries zur Kalibrierung nötig) |
| **K3. ANN-Recall unter Filterung und Löschung (Ground Truth & realistische Datensätze)** | **Geklärt:** Ground Truth muss **exakt (Brute-Force) ausschließlich über die aktuell lebende UND filter-erlaubte Teilmenge** nach jedem Mutationszyklus neu berechnet werden. Zufallsvektoren sind ungeeignet, da sie reale Clustering-/Attribut-Korrelationen verschleiern; stattdessen sind reale Text-Embeddings mit echten Metadaten-Schemata und kontrollierter Selektivität (0,1 %–100 %) erforderlich. HNSW-Löschungen erzeugen „Unreachable Points“ und degradieren den Recall progressiv. | FANNBench (Shi et al., 2025): 10 Algorithmen, 12 Methoden, bis 10 Mio. Vektoren, Selektivitäten 0,1 %–100 %; zeigt starke Abhängigkeit von Filter-Selektivität und Datensatz-Verteilung. Xiao et al. (2024): kontinuierliche HNSW-Updates/Löschungen erzeugen unerreichbare Knoten („Unreachable Points Phenomenon“) mit progressivem Recall-Verlust; MN-RU reduziert diesen. | `arXiv:2509.07789`, `arXiv:2407.07871` | **Hoch** (exakte Teilmengen-Ground-Truth und Lösch-Stresstests sind direkt auf die lokale Rust-ANN-Engine anwendbar) | **Mittel** (Brute-Force-Ground-Truth-Generator + Lösch-Zyklus-Benchmark in Rust: 2–3 Tage) |
| **K4. Best Practices für Latenz-Benchmarks auf Laptops (Ryzen 5 3500U, Tail-Latenz)** | **Geklärt:** Die aktuelle Messregel (CV < 15 %, Temp < 85 °C, kein Swap) ist eine gute Basis, aber **unzureichend gegen DVFS/Turbo-Boost-Artefakte und Coordinated Omission**. Best Practices: (1) CPU-Frequenz fixieren / Boost deaktivieren für algorithmische Vergleiche (oder explizit Cold-Burst vs. Thermal-Steady-State trennen), (2) Core-Pinning + SMT beachten, (3) Abkühlphasen / Warmup-Trennung, (4) Open-Loop-Lastmessung + HdrHistogram gegen Coordinated Omission, (5) statistische Wiederholungsplanung nach Kalibera & Jones. | Mytkowicz et al. (2009): selbst Link-Order oder Env-Variablen erzeugen systematischen Mess-Bias. Kalibera & Jones (2013): hierarchische Wiederholungen (Builds × Executions × Iterations) mit Konfidenzintervallen. Tene (Coordinated Omission): Closed-Loop-Benchmarks verstecken Stalls und verfälschen p95/p99 massiv; Abhilfe via Open-Loop + HdrHistogram. Laptop-DVFS-Studien zeigen bis zu ~50 % Taktreduktion unter Dauerlast. | Mytkowicz et al. (ASPLOS '09, ohne arXiv-ID), Kalibera & Jones (ISMM '13, ohne arXiv-ID), Gil Tene / HdrHistogram (Industrie-Standard, ohne arXiv-ID) | **Sehr hoch** (Ryzen 5 3500U ist eine 15W-TDP-Laptop-CPU mit starkem STAPM/Thermal-Throttling) | **Niedrig** (Linux `cpupower`/Pinning + `hdrhistogram` Crate in Rust: 1–2 Tage) |
| **K5. End-to-End-RAG-Metriken (RAGAS, ARES, eRAG) & Korrelation mit Retrieval-Metriken** | **Geklärt (negatives Kernergebnis):** Klassische Retrieval-Metriken (nDCG, MRR, Recall auf statischen Qrels) korrelieren **nur schwach** mit End-to-End-RAG-Antwortqualität und Faithfulness. **Downstream-aware Evaluation (eRAG)** verbessert die Korrelation (Kendall’s τ) massiv. Innerhalb von RAGAS/ARES korreliert **Context Precision/Relevance** am stärksten mit **Faithfulness**, während Faithfulness selbst eine orthogonale Achse bleibt (Halluzination trotz gutem Retrieval). | Salemi & Zamani (2024, eRAG): statische IR-Metriken korrelieren schwach mit End-to-End-RAG; eRAG steigert Kendall’s τ absolut um **+0,168 bis +0,494** (bei bis zu **50× weniger GPU-RAM** und **2,468× schneller**). RAGAS (Es et al., 2023) & ARES (Saad-Falcon et al., 2023): zerlegen RAG in Context Relevance, Faithfulness und Answer Relevance; ARES nutzt PPI (Prediction-Powered Inference) mit kleiner Human-Stichprobe für Konfidenzintervalle. | `arXiv:2309.15217`, `arXiv:2311.09476`, `arXiv:2404.13781` (SIGIR '24) | **Mittel–Hoch** (lokale Rust-Engine fokussiert Retrieval; für RAG-Qualität sind Context Precision + eRAG-artige Downstream-Checks relevanter als reines nDCG@10) | **Mittel–Hoch** (eRAG/ARES-PPI-Pipeline benötigt LLM-Inferenz-Budget für Eval) |

---


---

## 3. Vertiefung je Themenblock (A–K)

### Block A: Rangfusion und Kalibrierung

### 2.1 Warum RRF bei Recall@1 gegen Dense Retrieval verliert (A1 & A2)
Das im Ist-Stand gemessene Problem (Hybrid-RRF Recall@1 = 81,2 % vs. reines Dense = 87,5 % auf 16 Queries) deckt sich exakt mit den theoretischen und empirischen Befunden von **Bruch et al. (2022/2023, `arXiv:2210.11934`)**:
1. **Verlust der Score-Konfidenz:** RRF wandelt kontinuierliche Ähnlichkeits-Scores in reine Ordinalränge um. Wenn der Dense-Retriever für Rang 1 einen extrem hohen Cosine-Score (z. B. 0,92) und für Rang 2 einen deutlich niedrigeren Score (0,71) liefert, sieht RRF nur `1/(60+1) = 0,01639` vs. `1/(60+2) = 0,01613` – eine Differenz von lediglich **1,6 %**. Ein schwacher Treffer auf Rang 1 im BM25- oder Graph-Signal (oder ein moderater Treffer auf Rang 5 in beiden) überstimmt dadurch leicht einen eindeutigen Dense-Top-1-Treffer.
2. **Drei-Signal-Verstärkung (`w_vec=1,0`, `w_text=0,65`, `w_graph=0,35`):** Mit `w_text + w_graph = 1,0` haben die beiden nicht-semantischen Signale zusammen dasselbe Maximalgewicht wie das Dense-Signal. Bei `k=60` führt bereits ein gemeinsames Vorkommen eines mittelmäßigen Chunks in Text + Graph (z. B. Rang 10 und Rang 15) zu `0,65/70 + 0,35/75 = 0,01395`, was fast an Rang 1 von Dense (`1,0/61 = 0,01639`) heranreicht.
3. **Konvexe Kombination (CC) als überlegene Alternative:** Bruch et al. zeigen auf MS MARCO und BEIR, dass eine konvexe Kombination normalisierter Scores ($\sum_i w_i \cdot \text{norm}(s_i)$ mit $\sum w_i = 1$) RRF sowohl in-domain als auch out-of-domain signifikant übertrifft (z. B. MS MARCO nDCG@1000: 0,454 vs. 0,425). Entscheidend ist, dass CC die **Abstände zwischen Top-Scores** erhält und weitgehend robust gegenüber der Wahl der linearen Normalisierung (z. B. Min-Max oder Distribution-Based Score Fusion / Z-Score) ist.

### 2.2 Kalibrierung, Query-Adaptivität und Konsens-Boost (A3, A4, A5)
* **Sample-Effizienz (A3):** Während unkalibriertes RRF als Zero-Shot-Baseline dient, zeigen Bruch et al., dass für die Kalibrierung von CC weniger als 5 % der Trainingsdaten ausreichen. Für ein 3-Signal-System (2 freie Freiheitsgrade bei $\sum w_i = 1$) ist ein Validierungsset von **16 Queries jedoch statistisch unzureichend** (1 Query entspricht bereits 6,25 Prozentpunkten bei Recall@1!). Für belastbare Kalibrierung ohne Overfitting sind mindestens 50–100 Queries (besser ≥ 100 pro Goldset) mit Cross-Validation erforderlich.
* **Query-Adaptive Fusion (A4):** Die Forschung 2024–2026 bewegt sich klar von statischen Gewichten hin zu query-adaptiver Fusion:
  * **LLM-basiert (DAT, `arXiv:2503.23013`):** Bewertet die Top-1-Ergebnisse beider Retriever per LLM und kalibriert $\alpha$ dynamisch. Sehr stark (74,3 nDCG@10 auf MLDR/MIRACL, 92,5 % Oracle-Recovery), aber wegen LLM-Inferenz für eine 2–8-ms-CPU-Engine ausgeschlossen.
  * **Intervall-Erkenntnis (`arXiv:2610.12832`):** Ma et al. zeigen, dass das optimale Gewicht pro Query meist ein breites Intervall ist; statisches RRF liegt bereits für 10–38 % der Queries im Optimum. Das erklärt, warum einfache Heuristiken oft fast so gut sind wie teure neuronale Prädiktoren.
  * **Training-frei / CPU-tauglich (QARF, Rafeeq et al. 2026):** Nutzt im Index vorhandene Corpus-IDF-Statistiken der Query-Terme, um bei seltenen Fachbegriffen/Paragrafen/Aktenzeichen automatisch mehr Gewicht auf BM25 zu legen und bei konzeptuellen Queries mehr auf Dense. Das kostet **< 0,1 ms auf der CPU** und passt ideal zu deutschen Unternehmensdokumenten (Verträge, Paragrafen, Vertragsnummern).
* **Konsens-Boost / CombMNZ (A5):** Obwohl CombMNZ theoretisch den „Chorus Effect“ nutzt, zeigt die Hybrid-Literatur 2023–2025, dass harte Multiplikatoren bei heterogenen Retrievern (unbegrenztes BM25 vs. gebundenes Cosine) fragil sind. Bei deutschen Unternehmensdokumenten, in denen semantische Paraphrasen oft *nur* von Dense oder exakte Paragrafen *nur* von BM25 gefunden werden, bestraft CombMNZ genau diese komplementären Einzeltreffer.

### 2.3 CPU-Reranking: Cross-Encoder vs. kleine Listwise-LLMs (A6 & A7)
* **Cross-Encoder (A6):** Cross-Encoder bieten typischerweise den größten einzelnen nDCG@10-Sprung in RAG-Pipelines, skalieren aber linear mit der Kandidatenzahl $O(N)$ und quadratisch mit der Sequenzlänge. Auf einer 4C/8T-AVX2-CPU (Ryzen 5 3500U, ohne AVX-512 VNNI) sind nur sehr kompakte Modelle (≤ 33M Parameter wie `mmarco-mMiniLMv2` oder 6-Layer-MiniLM) via **ONNX Runtime + INT8-Quantisierung** bei **Top-30 bis Top-50** unter 100 ms zu halten. Ein solches Reranking liegt zwingend **außerhalb** des 2–8-ms-Hybrid-Budgets und sollte nur als optionaler, explizit zuschaltbarer 2nd-Stage-Modus angeboten werden.
* **Listwise-LLMs (A7):** Fortschritte wie **FIRST (`arXiv:2406.15657`)** (Single-Token-Logit-Decoding, 21–50 % schneller als autoregressives Decoding wie **RankVicuna** / **RankZephyr**) und kompakte 0,5B–1,5B-Backbones (**Rank1, `arXiv:2502.18418`**) machen Listwise-Reranking auf GPUs attraktiv. Auf einer Laptop-/Embedded-CPU ohne GPU-Beschleunigung bleibt der Prefill über 20–50 konkatenierte Dokumente (mehrere tausend Tokens Kontext) jedoch um Größenordnungen zu langsam.

### 2.4 Grenzen der Evidenz
* Fast alle zitierten Benchmarks (MS MARCO, BEIR, TREC DL, MLDR, MIRACL) testen **2-Wege-Hybrid (BM25 + Dense)**, nicht **3-Wege-Hybrid mit Graph-Signal**.
* Für deutschsprachige Unternehmensdokumente (Verträge, AGB, Komposita) existieren kaum dedizierte Fusions-Benchmarks; die Übertragbarkeit von BEIR/MIRACL muss daher auf den beiden internen Goldsets verifiziert werden.
* Exakte Latenzmessungen für `mmarco-mMiniLMv2` INT8 auf exakt einem AMD Ryzen 5 3500U (AVX2) liegen in der Literatur nicht vor und müssen lokal gebenchmarkt werden.

---

### Block B: Vektorindex, Quantisierung und Löschen

### B1. Crossover-Schwelle N: HNSW vs. exakter SQ8-SIMD-Scan
* **Stand der Forschung:** Ein exakter Flat-Scan hat Komplexität $O(N \cdot d)$, nutzt aber sequentielle Speicherzugriffe, Hardware-Prefetcher und AVX2-Vektorisierung nahezu am Bandbreitenlimit. Mit SQ8 sinkt der Speichertransfer pro Vektor um 4× (384 B statt 1.536 B bei $d=384$). HNSW (Malkov & Yashunin, arXiv:1603.09320) skaliert sublinear ($O(\log N)$), ist jedoch durch zufällige Speicherzugriffe (Pointer Chasing, L2/L3-Cache-Misses) und `visited`-Tracking gebremst.
* **Einordnung für das Zielsystem:** Bei $N=20.000$ und $d=384$ belegt der SQ8-Flat-Index nur $7{,}68\text{ MiB}$. Auf einem AMD Ryzen 5 3500U (4C/8T, AVX2, Dual-Channel DDR4 ~25–30 GB/s) ist ein linearer Scan dieser Größe in $\le 0{,}5\text{--}1{,}0\text{ ms}$ (single/multi-threaded) machbar — bei **100 % SQ8-Recall** (und nach f32-Rescoring der Top $\max(2k, 64)$ nahezu 100 % exaktem Recall) sowie 0 ms Index-Bauzeit.
* **Widersprüche & Grenzen:** Allgemeine Benchmarks nennen für f32 oft 2.000–5.000 als Crossover. Durch SQ8 + AVX2 verschiebt sich diese Grenze deutlich nach oben (~15k–50k bei $d=384$). Bei $d=1024$ steigt der Speichertransfer jedoch um Faktor $2{,}67\times$ ($20\text{k} \times 1024\text{ B} \approx 20{,}5\text{ MiB}$), sodass der Crossover dort eher bei ~8.000–10.000 liegt. Eine dimensionsabhängige Byte-Schwelle (z. B. $\text{Flat-Scan solange } N \cdot d \le 8\text{ MiB}$) ist daher robuster als eine fixe Vektorzahl $N=20.000$.

### B2. Löschstrategien für Graph-Indizes und Recall-Stabilität bei 10–50 % Löschungen
* **Stand der Forschung:** Das beobachtete Problem (Recall@10 fällt nach 50 % Löschungen mit `partial_rebuild` auf 0,436) ist ein klassisches Phänomen in dynamischen Proximity-Graphen:
  1. **Tombstones (Lazy Deletion):** Markieren Knoten als gelöscht, lassen aber Kanten bestehen. Bei >15–20 % Tombstones entstehen *Dead Ends*, die `efSearch`-Budgets aufzehren (2–3× höhere Latenz) und aktive Knoten über *Zero In-Degree* unerreichbar machen.
  2. **FreshDiskANN (Singh et al., arXiv:2105.09613):** Führt `StreamingMerge` ein — einen zweiphasigen sequentiellen Hintergrund-Merge (Delete-Phase + Patch-Phase mit $\alpha$-RNG-Pruning). Der Recall fällt initial leicht ab und stabilisiert sich nach ~20 Update-Zyklen (je 10 % Delete/Insert) auf stabilem Niveau.
  3. **MN-RU (Xiao et al., arXiv:2407.07871):** Adressiert gezielt das *Unreachable-Points*-Problem in HNSW bei Echtzeit-Updates durch modifizierte Nachbarschafts-Reparatur.
  4. **IP-DiskANN (Xu et al., arXiv:2502.13826):** Ersetzt Batch-Consolidation durch echtes **In-Place-Delete** einzelner Knoten mit stabilem Recall über lange Update-Streams.
  5. **CleANN (Zhang et al., arXiv:2507.19802):** Zeigt, dass periodische Global-Consolidation den Durchsatz um >10× einbrechen lässt, und löst dies durch *query-adaptive neighborhood cleaning*.
  6. **MERIT (Wu et al., arXiv:2607.29173):** Kombiniert Out-Neighbors und **In-Neighbors** des gelöschten Knotens mit lokalem **MST-Repair** auf 2-Hop-Kandidaten — mit Reparaturkosten nahe eines einzelnen Inserts.
* **Bewertung von Delete-and-Backfill (2-Hop + Diversitäts-Pruning):** Ja, 2-Hop-Kandidatensammlung mit RNG/$\alpha$-Diversitäts-Pruning ist Stand der Technik für lokales Repair, **sofern** auch die **In-Neighbors** (eingehende Kanten auf den gelöschten Knoten) bekannt oder über eine Rückwärts-Adjazenzliste/begrenzte Suche auffindbar sind. Ohne In-Neighbors verbleiben tote Referenzen und isolierte Subgraphen.

### B3. HNSW-Recall auf realen Embeddings vs. Zufallsdaten (LID & Hubness)
* **Stand der Forschung:**
  * **Zufallsdaten:** Hochdimensionale Zufallsvektoren (Uniform/Gaussian) sind nahezu äquidistant (Curse of Dimensionality), besitzen maximale intrinsische Dimension und keine Cluster-Struktur. Greedy Routing in HNSW verliert den Gradienten und bleibt in lokalen Minima hängen — ein Recall@10 von 0,604 bei `ef=64` ist daher erwartbar und **kein Indikator für einen Bug** im HNSW-Code.
  * **Reale Text-Embeddings:** Liegen auf niedrigdimensionalen, anisotropen Mannigfaltigkeiten mit stark variierender **Local Intrinsic Dimensionality (LID)** und ausgeprägter **Hubness**.
  * **Elliott & Clark (ICTIR 2024):** Zeigen, dass die Einfügereihenfolge nach punktweiser LID den HNSW-Recall um bis zu **12 Prozentpunkte** verschieben kann.
  * **Munyampirwa et al. (arXiv:2412.01940, *"Down with the Hierarchy: The 'H' in HNSW Stands for Hubs"*):** Belegen, dass in hohen Dimensionen nicht die Multi-Layer-Hierarchie, sondern natürlich entstehende **Hub-Highways** das schnelle Routing tragen. Dadurch erzielt HNSW auf realen Embeddings leicht $\ge 0{,}95$ Recall@10 bei moderatem `ef`, kann aber auf *Long-Tail-Queries* (niedrige Dichte, abseits der Hubs) still abfallen.
* **Konsequenz:** Zufallsdaten sofort als Recall-Gate abschaffen; stattdessen reale Text-Embeddings (inkl. Out-of-Distribution / Long-Tail-Queries) verwenden.

### B4. Quantisierung: SQ8 vs. RaBitQ / Extended RaBitQ / BQ+Rescoring / PQ
* **Stand der Forschung:**
  * **SQ8 (dimensionsweise mit Perzentil-Clipping + ADC):** 4× Kompression (1 B/dim), kein Training, robust gegen Streaming-Drift, sehr hoher nativer Recall. Bei $100\text{k} \times 384$ sind das nur **38,4 MiB** — weit unter dem 512-MiB-RSS-Gate.
  * **RaBitQ (Gao & Long, SIGMOD 2024, arXiv:2405.12497):** 1-Bit-Quantisierung (32× Kompression, 1024d $\to$ ~136 B) mit theoretischem Fehlerbound $O(1/\sqrt{D})$ und ~3× schnellerer Distanzberechnung über Bitwise-Ops/SIMD. Grenze: 1-Bit allein reicht ohne starkes f32-Rescoring oft nicht für $\ge 0{,}93$ Recall bei $d=384$.
  * **Extended RaBitQ (Gao et al., SIGMOD 2025, arXiv:2409.09913):** Verallgemeinert RaBitQ auf **2–6 Bit/dim**. Übertrifft klassisches SQ und PQ bei gleichem Byte-Budget und erreicht hohen Recall mit deutlich geringerem Rescoring-Bedarf bei SQ-ähnlicher Query-Latenz.
  * **Binary Quantization (BQ) + Rescoring:** 32× Kompression, >99 % relativer Recall bei $d \ge 1024$ (z. B. OpenAI 1536–3072d) mit Oversampling ($4\times K$) + f32-Rescoring. Bei $d=384$ (<512d) verliert rohes BQ jedoch zu viel Signal.
  * **PQ (Product Quantization):** Erfordert Codebook-Training und degradiert unter Streaming-Updates/Drift — für lokale eingebettete Engines mit dynamischen Daten überholt.
* **Lohnt sich RaBitQ unterhalb von $10^6$?** Bei $10^3\text{--}10^5 \times 384$ reicht SQ8 völlig aus (einfacher, kein Rotations-Overhead). Bei $10^6 \times 1024$ (SQ8 = 1 GiB > 512 MiB RSS-Gate!) wird **Extended RaBitQ (4-bit)** (512 MiB $\to$ bzw. 2–4 Bit ~256–512 MiB) jedoch hochrelevant für RSS, L3-Cache-Effizienz und Kaltstart.

### B5. Matryoshka-Embeddings & Dimensionsreduktion mit Rescoring
* **Stand der Forschung:** **Matryoshka Representation Learning (MRL)** (Kusupati et al., NeurIPS 2022, arXiv:2205.13147) trainiert Embeddings so, dass Präfixe (z. B. 256d aus 1024d) eigenständig nutzbar sind. Moderne mehrsprachige Modelle wie **`jina-embeddings-v3`** (arXiv:2409.10173, unterstützt 1024/512/256/128/64/32d) und **`BGE-M3`** (arXiv:2402.03216) zeigen auf MMTEB/MTEB, dass 256d einen moderaten, glatten nDCG@10-Abfall aufweisen, der durch **zweistufiges Rescoring** (Shortlist Top-100 mit 256d SQ8, Rescoring mit 1024d f32 von Disk/mmap) nahezu vollständig kompensiert wird.
* **Grenzen:** Funktioniert nur bei explizit MRL-trainierten Modellen (nicht durch naives Abschneiden beliebiger Modelle). Bei Low-Resource-Sprachen und <256d steigt das Risiko von Recall-Verlusten in der ersten Stufe.

### B6. Asynchroner Flat-Tail / Delta-Puffer (LSM-VEC, SPFresh)
* **Stand der Forschung:** Die Entkopplung von Write-Pfad und Graph-Struktur ist zentrales Architekturprinzip moderner Streaming-Vektorindizes:
  * **SPFresh (Xu et al., arXiv:2410.14452):** Inkrementelle In-Place-Updates via LIRE-Protokoll ohne globale Rebuilds.
  * **LSM-VEC (Zhong et al., arXiv:2505.17152):** Speichert die HNSW-Basisschicht in einem graph-orientierten LSM-Tree getrennt von den Rohvektoren; reduziert Write-Amplification um bis zu **15×** und hält P99/P99.9-Latenzen unter kontinuierlicher Last stabil.
* **Kosten des bestehenden Flat-Tails (bis 8.192 Slots):**
  * Speicher: $8.192 \times 384\text{ B (SQ8)} \approx 3{,}15\text{ MiB}$.
  * Query-Kosten: Ein AVX2-Scan über 3,15 MiB dauert ~0,2–0,4 ms und kann parallel zum HNSW-Search laufen.
  * Commit-Gewinn: Entfernt die synchronen **3,74 ms / 100 Inserts** vollständig aus dem Commit-Pfad; die HNSW-Einfügung erfolgt asynchron im Hintergrund-Thread beim Flush des Tails.

### B7. mmap-Snapshot ohne Deserialisierung & Kaltstart < 1 s
* **Stand der Forschung:** `mmap()` eliminiert Parsing/Deserialisierung (<1 ms Setup), verschiebt aber die I/O-Kosten in **Hard Page Faults** bei den ersten Queries. Da HNSW-Traversals zufällig über den gesamten Graphen springen, versagt das OS-Read-Ahead, was zu massiven P99-Latenzspitzen bei kaltem Seitencache führt.
* **Speicher- und Seitencache-Rechnung (384d SQ8 + HNSW $M=16$, ~16–32 Nachbarn à 4 B $\approx 128\text{--}256\text{ B/Knoten}$):**
  * **$100\text{k}$ Vektoren:** SQ8 = 38,4 MiB + Graph $\approx 25\text{ MiB} \implies \mathbf{\sim 64\text{ MiB}}$ gesamt. Ein sequentielles `madvise(MADV_WILLNEED)` liest 64 MiB von NVMe (~1–3 GB/s) in **20–65 ms** (SATA SSD ~130 ms) — **Kaltstart $\le 1\text{ s}$ sicher erfüllt**.
  * **$10^6$ Vektoren:** SQ8 = 384 MiB + Graph $\approx 250\text{ MiB} \implies \mathbf{\sim 634\text{ MiB}}$ gesamt. Hier sprengt ein Voll-Preload das 512-MiB-RSS-Gate. Lösung aus der Literatur: Obere HNSW-Layer + Entry-Points pinnen (`MADV_WILLNEED`), untere Layer per `MADV_RANDOM` on-demand laden und Knoten nach Graph-Lokalität anordnen (*Locality-Aware Layout*).

### B8. Kostenformel für Graph-Rebuild nach massiven Löschungen (<50 % lebend)
* **Stand der Forschung:** Literatur (u. a. Graph-Merging via IGTM/CGTM, Ponomarenko, arXiv:2505.16064; Rewind-HNSW, arXiv:2612.03064) bestätigt: Ab **15–30 %** Tombstones steigen Latenz und Recall-Verlust spürbar; bei **50 %** ist der ökonomische Kipppunkt erreicht (toter Speicher = lebender Speicher).
* **Parametrisierbare Entscheidungsregel (Amortisationsmodell):**
  Ein Hintergrund-Rebuild über $N_{\text{live}}$ Knoten kostet $T_{\text{rebuild}} \approx N_{\text{live}} \cdot c_{\text{ins}}$ (bei gemessenen $3{,}74\text{ ms}/100\text{ Inserts} \approx 37{,}4\text{ }\mu\text{s/Insert}$ sind das bei $50\text{k}$ lebenden Knoten nur **~1,87 s** im Hintergrund!).
  Der Rebuild lohnt sich sofort, wenn entweder:
  1. **Recall-Gate:** $\text{tombstone\_ratio} \ge \theta_{\text{del}}$ (empfohlen $\theta_{\text{del}} = 0{,}25\text{--}0{,}30$ ohne In-Place-Repair bzw. $0{,}50$ mit 2-Hop-Repair), **oder**
  2. **Latenz-Amortisation:** $Q_{\text{expected}} \cdot \Delta t_{\text{query}}(\text{tombstone\_ratio}) > T_{\text{rebuild}}$.

---

### Block C: Gefilterte Vektorsuche

### C1: Schwellwerte & Kostenmodelle für die Planwahl
- **Analyse des Ist-Stands:** Die aktuelle Heuristik wählt (A) exakten Scan bei $\sigma \cdot N \le \max(4096, 2 \cdot ef \cdot m)$, (B) ACORN dazwischen, und (C) Post-Filter bei $\sigma \ge 0{,}5$.
  - **Untere Schwelle (4096):** Bei $N = 10^6$ und $\sigma = 1\,\%$ beträgt die erlaubte Menge $10\,000$ Vektoren. Mit der aktuellen Schwelle 4096 fällt diese Anfrage in Plan (B) (ACORN) und dauert **809 µs**. Die Literatur (`arXiv:2602.11443`, MoReVec) zeigt jedoch klar, dass Graph-Indizes bei niedriger Selektivität durch zufällige Speicherzugriffe (Pointer Chasing) und 2-Hop-Expansionen oft langsamer sind als ein linearer SIMD-Scan über die gefilterte Menge — insbesondere wenn quantisierte Vektoren (Int8/SQ8 oder Binary/RaBitQ) im L2/L3-Cache gescannt werden.
  - **Obere Schwelle ($\sigma \ge 0{,}5$):** Das Overfetch-Modell $\lceil k / \sigma \rceil \cdot 1{,}2$ basiert auf der Annahme **unkorrelierter** Filter (erwartete Trefferzahl $\propto \sigma$). Bei stark negativ korrelierten Filtern (Query liegt weit weg vom erlaubten Cluster) kann selbst bei $\sigma = 0{,}5$ ein 1,2×-Overfetch zu wenige Treffer liefern.
- **Stand der Forschung bei Kostenmodellen:**
  - **VBASE (Zhang et al., OSDI 2023):** Führt *Relaxed Monotonicity* ein, um nicht starr zwischen Pre- und Post-Filter zu wählen, sondern während der Vektortraversierung dynamisch zu entscheiden, wann auf relationale Filterung umgeschaltet wird.
  - **NaviX (`arXiv:2506.23397`, PVLDB 2025):** Zeigt, dass *globale* Selektivität $\sigma$ irreführend ist. Stattdessen misst NaviX in jeder HNSW-Iteration die **lokale Selektivität** in der unmittelbaren Nachbarschaft des aktuellen Knotens $c_{\min}$ und wählt pro Schritt dynamisch die günstigste Traversierungsheuristik.
  - **Lernbasierte Planer (2026):** *Efficient Filtered-ANN via Learning-based Query Planning* (`arXiv:2602.17914`) und *Query-aware Routing* (`arXiv:2606.19898`) zeigen, dass kein einzelnes Verfahren alle Workloads dominiert. Leichtgewichtige ML-Router (Features: $N$, $d$, $\sigma$, Verteilungsstatistiken) schlagen statische Schwellwerte deutlich.
  - **Grenzen der Evidenz für unser System:** Die meisten Benchmarks messen auf Server-CPUs (32–64 Kerne, große L3-Caches) oder SSD-basierten Systemen (DiskANN, NaviX). Die exakte Break-Even-Schwelle zwischen AVX2-Scan und ACORN auf einem **Ryzen 5 3500U (4 MB L3-Cache, Dual-Channel DDR4)** ist hardwareabhängig und **ungeklärt** (siehe Experimentplan).

### C2: ACORN-1 vs. ACORN-$\gamma$ und neuere Verfahren
- **ACORN-1 vs. ACORN-$\gamma$ (`arXiv:2403.04871`, SIGMOD 2024):**
  - **ACORN-$\gamma$** erweitert den HNSW-Graph beim Bau auf $\gamma \cdot M$ Nachbarn (mit Kompressionsheuristik). Dadurch bleibt der Subgraph auch bei $\sigma = 1\,\%$ zusammenhängend ($\sim 96\,\%$ Recall@10), jedoch steigen RAM-Bedarf und Build-Zeit erheblich — kritisch bei unserem **8–9,6 GB RAM-Limit** für bis zu $10^6$ Vektoren à 384–1024d.
  - **ACORN-1 ($\gamma = 1$)** vermeidet den Index-Overhead und führt stattdessen zur Suchzeit 2-Hop-Expansionen (Nachbarn von Nachbarn) durch. Bei $\sigma = 10\,\%$ funktioniert das sehr gut. Bei $\sigma = 1\,\%$ entsteht jedoch ein doppeltes Problem:
    1. **Latenz-Explosion (809 µs):** Im 2-Hop werden $O(M^2)$ Kandidaten geprüft (z. B. $16^2 = 256$ oder $32^2 = 1024$ pro Pop), was bei 384–1024d-Vektoren massive Cache-Misses und Distanzberechnungen auslöst.
    2. **Recall Collapse:** Wenn 99 % der Knoten wegfallen, zerfällt der Graph in isolierte Inseln; die Suche läuft in lokale Minima und triggert den teuren Fallback von (B) auf (A).
- **Neuere Verfahren (2025–2026), die ACORN schlagen oder verbessern:**
  - **RACORN (`arXiv:2607.00768`, Juli 2026):** Direkt auf ACORN-1 aufbauend für extreme Selektivität ($\sigma \le 1\,\%$). Nutzt *Adaptive Search Fallback* (Knoten, die den Filter nicht erfüllen, dienen temporär als Navigationsbrücken ohne komplette 2-Hop-Explosion) und *Stride Sampling*, um $>0{,}95$ Recall bei $\sigma < 1\,\%$ ohne $\gamma$-Index-Expansion zu halten.
  - **Partition-basierte Indizes (IVFFlat / IVF-PQ):** Laut MoReVec (`arXiv:2602.11443`, VLDB 2026) schlagen partitionierte Indizes (IVF) bei niedriger Selektivität häufig Graph-Indizes (HNSW/ACORN), da die Roaring-Bitmap direkt mit den Invertierten Listen geschnitten werden kann (keine Graph-Degeneration).
  - **Spezialisierte Filter-Indizes:** Für Bereichsfilter schlagen SeRF/iRangeGraph/DSG ACORN deutlich; für diskrete Tags mit hoher Häufigkeit schlagen Tag-partitionierte Graphen (wie ParlayANN im Big-ANN'23 Track) ACORN.

### C3: Korrelierte vs. unkorrelierte Filter & Benchmarks
- **Verhalten:**
  - **Unkorrelierte Filter** (z. B. zufälliges Attribut, orthogonal zum Embedding): Die gültigen Punkte sind gleichmäßig über den gesamten Vektorraum verstreut. Bei $\sigma = 1\,\%$ sind im Schnitt 99 von 100 direkten Nachbarn ungültig $\to$ Graph-Traversierung degeneriert.
  - **Korrelierte Filter** (z. B. Dokument-Kategorie, Projekt-Ordner, Autor, semantisch geclusterter Zeitabschnitt): Die gültigen Punkte liegen räumlich eng beieinander. Sobald die Suche den Cluster erreicht, ist die **lokale Selektivität** hoch ($\gg \sigma$), und die Traversierung konvergiert extrem schnell. **Aber:** Wenn der globale HNSW-Einstiegspunkt weit außerhalb des Clusters liegt, findet die Traversierung (besonders bei ACORN-1) den Cluster u. U. gar nicht erst (Recall-Abfall), es sei denn, der Einstiegspunkt wird aus der Roaring-Bitmap gesampelt (Multi-Entry-Point aus der erlaubten Menge).
- **Benchmarks:**
  - **Big-ANN NeurIPS 2023 Filtered Track (`arXiv:2409.17424`):** Nutzt **YFCC-10M** (10M 192d CLIP-Embeddings, $>200\text{k}$ Tags aus Beschreibungen, Kamera, Jahr, Land — realistische Mischung aus korrelierten und unkorrelierten Filtern). Open-Source-Sieger **ParlayANN** erreichte 37.902 QPS bei Recall@10 $\ge 90\,\%$ durch Hybridisierung (Vamana-Graph für häufige Tags, sequentieller Scan für seltene Tags).
  - **MoReVec (`arXiv:2602.11443`, VLDB 2026):** 768d Text-Embeddings mit relationalem Schema und der neuen Metrik **Global-Local Selectivity (GLS)** zur Quantifizierung von Filter-Vektor-Korrelation.

### C4: Bereichsfilter auf Zeitstempeln (`valid_from`/`valid_to`)
Hier muss scharf zwischen **Punkt-Zeitstempeln** ($t_i \in [l_q, r_q]$) und **Gültigkeitsintervallen** ($[\text{valid\_from}_i, \text{valid\_to}_i]$ überlappt $[l_q, r_q]$ oder enthält $t_q$) unterschieden werden:
1. **Punkt-Zeitstempel (Range-Filtering ANN, RFANN):**
   - **SeRF (`arXiv:2210.14958`, SIGMOD 2024):** Komprimiert $n$ präfix-gefilterte Graphen verlustfrei in einen Segment-Graphen; der 2D-Segment-Graph für beliebige $[l_q, r_q]$ braucht im Schnitt $\mathcal{O}(n \log n)$ Speicher. Nachteil: statisch (Vorsortierung nach Attribut nötig).
   - **Window Filters (`arXiv:2402.00943`, ICML 2024):** Hierarchische Window-Search-Trees (B-Window-Tree) über Label-Intervalle.
   - **iRangeGraph (`arXiv:2409.02571`, SIGMOD 2024):** Materialisiert kompakte „Elemental Graphs“ und improvisiert zur Laufzeit einen Range-Graph on-the-fly.
   - **DSG (VLDB 2025) & WoW (`arXiv:2508.18617`, 2025):** Lösen das Statik-Problem von SeRF/Window-Filters und unterstützen **dynamische Inserts** ohne kompletten Rebuild.
2. **Echte Gültigkeitsintervalle (`valid_from` / `valid_to`, RRANN / IFANN):**
   - **RRANN / MSTG (`arXiv:2605.26474`, KDD 2026):** Formalisiert *Range-Range Filtering ANN* (Containment & Overlap) und führt den *Multi-Segment Tree Graph (MSTG)* ein.
   - **URNG / UG (`arXiv:2606.11789`, Juni 2026):** Einheitlicher *Unified Interval-aware Relative Neighborhood Graph* für diverse Intervall-Semantiken in einem Index.
- **Kritische Einordnung für unsere Rust-Engine ($\le 10^6$ Chunks, 8–9,6 GB RAM):**
  - Spezialisierte Intervall-Graphen (MSTG, URNG, DSG) erfordern eigene Graph-Strukturen parallel zum Haupt-HNSW und erhöhen RAM-Bedarf sowie Wartungskomplexität bei Updates/Deletes erheblich.
  - Wenn `valid_from`/`valid_to` über einen kompakten Intervall-Index (z. B. sortierte Arrays / Interval-Tree / B-Tree) in $< 20\,\mu\text{s}$ eine **Roaring-Bitmap** erzeugen kann, reduziert sich das Problem auf C1/C2 (schneller AVX2-Scan bei kleinem $\sigma \cdot N$, sonst RACORN-1 / lokales Routing). Ein dedizierter Intervall-Graph lohnt sich erst, wenn Zeitbereichs-Queries mit $\sigma \in [1\,\%, 20\,\%]$ der dominante Bottleneck bleiben.

---

### Block D: Lexikalische Suche und deutsche Sprache

### D1 & D2: Komposita-Zerlegung (Lexikalisch vs. Dense)
- **Stand der Forschung (BM25):** Die Grundlagenarbeit von Braschler & Ripplinger (2004) sowie CLEF-Evaluationen (u. a. Monz & de Rijke) belegen konsistent, dass Decompounding im Deutschen den größten Einzelhebel für lexikalisches Retrieval darstellt (+11 % bis +23 % MAP, bei kurzen Queries noch höher). Unsupervised N-Gramm-Verfahren wie **CharSplit** (Tuggener 2016) und semantische Splitter wie **SECOS** (Riedl & Biemann 2016) lösen das Out-of-Vocabulary-Problem (OOV) rein lexikonbasierter Splitter (**jWordSplitter**, **BananaSplit**) bei produktiven Fach-Komposita (z. B. *Datenschutzfolgenabschätzungsbericht*).
- **Ganzwort-Indexierung:** Reine Substitution (Kompositum löschen, nur Teile speichern) führt zu Präzisionsverlusten bei lexikalisierten Komposita (*Krankenhaus* vs. *krank* + *Haus*). Die Literatur empfiehlt **Hybrid-Indexierung** (Ganzwort *und* Konstituenten an derselben Token-Position, ggf. mit leicht geringerem Gewicht für Konstituenten).
- **Widerspruch / Grenze bei Dense Retrieval (D2):** Minixhofer et al. (`arXiv:2305.14214`, *CompoundPiece*, EMNLP 2023) zeigen, dass Standard-Subword-Tokenizer (SentencePiece/BPE) Komposita oft morphologisch inkorrekt schneiden. Dies wird jedoch *nicht* durch externes Pre-Splitting vor einem eingefrorenen Embedding-Modell gelöst (was die Trainingsverteilung verletzt), sondern durch Tokenizer-Integration im Pre-Training oder durch **Hybrid-Suche** (BM25 mit Decompounding + Dense Retrieval auf unzerlegtem Originaltext).

### D3: BM25F-Parameter für kurze Chunks
- **Stand der Forschung:** Klassische TREC-Werte ($k_1 = 1{,}2, b = 0{,}75$) gelten für lange Dokumente. Für kurze Passagen (60–450 Wörter, vgl. MS MARCO) hat sich durch Anserini/Pyserini **$k_1 = 0{,}9, b = 0{,}4$** als robuster Standard etabliert.
- **Grenzen der Evidenz:** Für **BM25F** mit strukturierten RAG-Chunks (`Überschriftenpfad`, `Titel`, `Body`) existiert keine universelle Studie zu optimalen Feldgewichten auf deutschen Unternehmensdokumenten. Insbesondere ein Gewicht von **2,0** auf einen mehrstufigen *Überschriftenpfad* (Breadcrumb) kann problematisch sein, da lange Pfade generische Oberbegriffe (z. B. „Vertrag“, „Allgemeines“) übergewichten. Dies bleibt bis zur eigenen Messung `ungeklärt`.

### D4: Learned Sparse Retrieval (SPLADE & BGE-M3 Sparse)
- **Stand der Forschung:** **SPLADE-v3** (`arXiv:2403.06789`) setzt neue Bestmarken für englisches Sparse-Retrieval (>40 MRR@10 MS MARCO), ist aber primär auf Englisch (BERT-Basis) trainiert und erfordert auf CPU sowohl beim Ingest als auch bei der Query-Encodierung teure Transformer-Forward-Passes (~40 ms/Query auf 1 Core selbst mit Optimierungen nach `arXiv:2207.03834`). Neuere *Inference-Free*-Ansätze (2025) eliminieren das Query-Encoding durch Lookup-Tabellen, sind aber für Deutsch kaum als fertige Open-Source-Checkpoints verfügbar.
- **BGE-M3 Sparse (`arXiv:2402.03216`):** Liefert lexikalische Gewichte auf XLM-R-Subword-Ebene direkt aus demselben Forward-Pass wie der Dense-Vektor. Auf **MIRACL-de** ist die reine Sparse-Komponente mit **32,2–36,3 nDCG@10** deutlich schwächer als Dense (**56,8–62,1**), kann aber im Hybrid-Scoring ohne zusätzliche Modell-Inferenz genutzt werden. Für exakte deutsche Kennungen (D6) bleibt jedoch ein echtes BM25 auf Wort-/Regex-Ebene unverzichtbar, da XLM-R-Subwords Zahlen und Codes zerschneiden.

### D5: Block-Max WAND vs. MaxScore vs. Exhaustive bei $\le 10^6$ Chunks
- **Stand der Forschung:** Arbeiten rund um **PISA** (Mallia, Mackenzie et al.) zeigen, dass **Block-Max WAND (BMW)** primär bei großen Web-Indizes ($10^7\text{–}10^9$ Dokumente) mit langen Posting-Listen glänzt. Bei kleinen bis mittleren Indizes ($10^3\text{–}10^5$ Chunks) passen >90 % der Terme in einen einzigen Block (<128 Postings). Hier verursacht BMW unnötigen Metadaten-, Speicher- und Pivot-Sortier-Overhead. **MaxScore** oder einfache **Exhaustive/Score-at-a-Time-Auswertung** (RAM-resident, AVX2-vektorisierbar) sind in diesem Regime oft schneller.
- **Praxis-Folgerung:** Da die Rust-Engine BMW bereits implementiert hat, ist kein Rückbau nötig, aber ein **adaptiver Dispatch** (Exhaustive für kurze Listen / kleine Segmente, MaxScore oder BMW nur für lange Listen) ist die optimale Lösung.

### D6: Exakte Kennungen (Aktenzeichen, IBAN, Paragraphen)
- **Stand der Forschung:** In juristischen und technischen Retrieval-Benchmarks (COLIEE, GerDaLIR) ist BM25 bei exakten Referenzen und alphanumerischen Codes dem Dense Retrieval weit überlegen. Die Hauptfehlerquelle ist nicht die BM25-Formel, sondern die **Tokenisierung** (Entfernen von `§`, Zerlegen an `/`, `-`, `.`, Leerzeichen in IBANs). Neuere Arbeiten (z. B. `arXiv:2605.18561`) weisen zudem darauf hin, dass Standard-Log-IDF sehr seltene Kennungen bei generischer Tokenisierung zu schwach separiert.
- **Best Practice:** Eine vorgelagerte **Regex-Erkennung** vor Umlautfaltung/Stemming/Decompounding, die Muster wie IBAN (`DE\d{2}[0-9 ]{18,}` $\rightarrow$ leerzeichenloses Atom-Token), Paragraphen (`§\s*\d+[a-z]?(?:\s*Abs\.\s*\d+)?` $\rightarrow$ kanonisches Token + Einzelteile) und Aktenzeichen/Produktnummern sowohl **atomar** als auch in sinnvollen Teil-Tokens indexiert.

### D7: Deutsche Benchmarks und <600M Embedding-Modelle
- **Benchmarks:** Für die Ziel-Domäne (deutsche Unternehmensdokumente inkl. Verträge/AGB) bilden **GerDaLIR** (Recht), **GermanDPR / GermanQuAD** (allgemeines deutsches QA/Retrieval) sowie **MIRACL-de** und **mMARCO-de** (via **MMTEB**, `arXiv:2502.13595`) die beste Evaluationsbasis.
- **Modelle (<600M):** `bge-m3` (~567M, 8192 Token, Apache 2.0) ist aktuell der stärkste kommerziell frei nutzbare Allrounder. `jina-embeddings-v3` (570M, 8192 Token, Matryoshka) ist technisch ebenbürtig, unterliegt aber der `CC-BY-NC-4.0`-Lizenz. `multilingual-e5-large` (~560M, MIT) ist durch das 512-Token-Limit für längere Chunks (bis 450 Wörter $\approx$ 600–750 Subword-Tokens im Deutschen) bereits grenzwertig.

---

### Block E: Chunking, Kontextkonstruktion und Token-Budget

### E1. Optimale Chunkgröße und Chunking-Strategien
Der aktuelle Forschungsstand (2024–2025) widerlegt die Annahme, dass es eine universell optimale Chunkgröße gibt. Bhat et al. (`arXiv:2505.21700`, Fraunhofer IAIS) zeigen in einer Multi-Dataset-Analyse, dass die optimale Chunkgröße primär von der **Anfrageart** und dem **Embedding-Modell** abhängt:
- **64–128 Token** maximieren die Präzision bei faktischen Einzel-Entitäts-Anfragen (besonders bei feingranularen Modellen wie Snowflake).
- **256–512 Token** bilden den stabilen Kompromiss für gemischte Unternehmens-Workloads und allgemeines QA.
- **512–1024+ Token** sind nur für Multi-Hop-Synthese und narrative Dokumente vorteilhaft (z. B. mit globalen Modellen wie Stella).

Für unsere Rust-Engine ist besonders das Ergebnis von Qu, Tu & Bao (`arXiv:2410.13070`, NAACL Findings) entscheidend: **Semantic Chunking** (Einbettungs-Ähnlichkeit zwischen Sätzen zur Grenzfindung) rechtfertigt seinen hohen Rechenaufwand nicht – einfaches Fixed-Size- bzw. rekursives Struktur-Chunking liefert vergleichbare oder bessere Ergebnisse. Propositions (`arXiv:2312.06648`, EMNLP 2024) und LLM-gestützte Segmentierer wie LumberChunker (`arXiv:2406.17526`) steigern zwar die Informationsdichte, setzen aber LLM-Inferenz zur Indexierungszeit voraus, was bei ≤ 10⁶ Chunks auf einer 4-Kern-CPU ausgeschlossen ist. Der **Ist-Stand** (UAX-#29, Ziel 300 Wörter ≈ 450–540 dt. Token, Strukturpriorität Überschrift > Absatz/§ > Liste > Satz > Wort) ist daher exzellent begründet.

### E2. Contextual Retrieval vs. strukturelle Präfixe (Überschriftenpfad)
Anthropic (Sept. 2024) popularisierte *Contextual Retrieval*: Ein LLM generiert pro Chunk einen 50–100 Token langen situativen Kontext auf Basis des Gesamtdokuments, der sowohl vor dem Embedding als auch vor dem BM25-Index vorangestellt wird. Die Top-20-Fehlerrate sank um **49 %** (bzw. **67 %** mit Reranker). Merola & Singh (`arXiv:2504.19754`, ECIR 2025) bestätigen akademisch, dass Contextual Retrieval die semantische Kohärenz besser bewahrt als Late Chunking, weisen aber auf den enormen Rechen- und Token-Aufwand hin.

**Grenze der Evidenz:** Es fehlen systematische, kontrollierte arXiv-Benchmarks, die **deterministische Struktur-Präfixe** (Dokumenttitel + hierarchischer Überschriftenpfad bis 6 Ebenen, wie in unserem Ist-Stand) direkt gegen **LLM-generierte Kontext-Präfixe** auf deutschsprachigen Unternehmensdokumenten (Verträge, Handbücher, Richtlinien) vergleichen. Da unsere Engine CPU-only arbeitet, ist der Überschriftenpfad (+ Dateiname/Dokumenttitel) die einzig skalierbare Baseline; LLM-Präfixe wären nur für eine kleine, hochkritische Teilmenge (z. B. < 10⁴ Chunks) denkbar.

### E3. Late Chunking auf CPU und für Deutsch
Günther et al. (`arXiv:2409.04701`, Jina AI) zeigen, dass *Late Chunking* (gesamtes Dokument durch einen 8k-Transformer schicken, danach erst Token-Spans pro Chunk mean-poolen) anaphorische Bezüge („das Unternehmen“, „dieser Paragraph“) erhält und auf langen MTEB-Datensätzen (z. B. NFCorpus: 23,46 % → 29,98 % nDCG@10) deutliche Gewinne ohne Nachtraining erzielt. Da multilinguale 8k-Encoder wie `jina-embeddings-v3` Deutsch nativ unterstützen, ist das Verfahren sprachlich übertragbar.

**Grenze der Evidenz & CPU-Realität:** Auf einer Ryzen 5 3500U CPU (AVX2, 8–9,6 GB RAM) skaliert die Self-Attention quadratisch mit der Sequenzlänge ($O(L^2)$). Ein 8.192-Token-Forward-Pass ist auf der CPU um ein Vielfaches langsamer und speicherintensiver als 16 separate 512-Token-Pässe. Zudem arbeitet Late Chunking rein auf den dichten Vektoren und verbessert (im Gegensatz zu Text-Präfixen) **nicht** den BM25-Index. Bei 512-Token-Encodern verpufft der Effekt fast vollständig.

### E4. Diversität (MMR), DPP, Submodular und Knapsack
Die Literatur 2024–2025 bestätigt klar, dass reine Top-k-Ähnlichkeit zu Redundanz führt und das Token-Budget verschwendet. *Diversity Enhances an LLM's Performance in RAG* (`arXiv:2502.09017`) belegt, dass MMR/FPS-Diversität sowohl Recall als auch Antwortqualität steigert. In der Praxis liegt der optimale Trade-off-Parameter bei **$\lambda \in [0,5; 0,7]$** (Ist-Stand: $\lambda = 0,7$). Neuere Arbeiten wie *DL-MMR* (`arXiv:2503.09249`, NAACL Findings) berücksichtigen zusätzlich die Dokumentlänge, während *Relevant Information Gain* (`arXiv:2407.12101`, EMNLP 2024) MMR probabilistisch ersetzt.

Die Kombination aus Diversität und hartem Token-Budget wird theoretisch als **Knapsack-beschränkte submodulare Maximierung** (z. B. Submodular-RAG / S-RAG) formuliert, bei der ein gieriger Algorithmus nach marginalem Nutzen pro Token-Kosten eine $(1 - 1/e)$-Approximationsgarantie liefert. Unser Ist-Stand (`MMR λ=0,7` + `max 3 Chunks/Dok` + gieriges Packing nach `score/token_cost` mit 3 % Marge) bildet diese Theorie bereits sehr gut und extrem schnell (bei $k=50$ im Sub-Millisekunden-Bereich in Rust) ab.

### E5. „Lost in the Middle“ bei 3–14B-Modellen mit 32k+ Kontext
Liu et al. (`arXiv:2307.03172`, TACL 2024) etablierten die U-förmige Leistungskurve. Aktuelle Studien (2024–2026, u. a. `arXiv:2510.10276`) zeigen, dass das Phänomen auch bei modernen 32k+-Modellen (Llama-3, Qwen2.5) **nicht verschwunden** ist – nominale Kontextlänge entspricht nicht effektiver Aufmerksamkeitskapazität („Context Rot“). Insbesondere kleine Modelle (3–14B) leiden unter begrenzter Parameterkapazität bei dichtem, verrauschtem Kontext.

**Widerspruch / Nuance:** Während synthetische „Needle-in-a-Haystack“-Tests klare Vorteile für U-förmige Anordnung (`EdgesFirst`) zeigen, weisen Reproduzierbarkeitsstudien mit realem Retrieval-Rauschen darauf hin, dass der Effekt kleiner ausfällt als erwartet und stark vom jeweiligen Modell abhängt. Gleichzeitig steht `EdgesFirst` im direkten **Zielkonflikt** mit Prefix-Caching (E6).

### E6. KV-Cache / Prefix-Caching auf der CPU und Chunk-Ordnung
Auf einer CPU-only-Maschine ist der Prefill (Prompt-Verarbeitung) der dominierende Latenzfaktor (TTFT). Die Literatur zeigt enorme Einsparpotenziale:
- **Prompt Cache** (`arXiv:2311.04934`): bis **60×** TTFT-Speedup auf der **CPU** (vs. 8× auf GPU) durch modulare Wiederverwendung.
- **RAGCache** (`arXiv:2404.12457`): bis **4×** TTFT-Reduktion durch hierarchischen Knowledge-Tree.
- **CacheBlend** (`arXiv:2405.16444`, EuroSys 2025 Best Paper): **2,2×–3,3×** TTFT-Reduktion bei beliebiger Chunk-Position durch selektive Rekomputation.
- **TurboRAG** (`arXiv:2410.07590`): bis **9,4×** (Ø 8,6×) TTFT-Reduktion durch Offline-Precomputing von Chunk-KV-Caches.

**Architektur-Konsequenz für 8–9,6 GB RAM:** Offline-KV-Caches (TurboRAG) oder komplexe KV-Fusion (CacheBlend) sprengen das RAM-Budget von 8–9,6 GB (ein einzelner KV-Cache für 10⁶ Chunks benötigt Hunderte GB). Praktikabel ist dagegen **exaktes Prefix-Caching** (z. B. in `llama.cpp`), bei dem die **Chunk-Ordnung** über die Trefferquote entscheidet. Neuere Arbeiten (2025–2026, z. B. CacheWeaver, RAGBoost) zeigen, dass **stabile, frequenz- oder präfixbaum-orientierte Sortierung** (`StableFirst`: häufig abgerufene Dokumente/Chunks immer zuerst, deterministisch sortiert) die Median-TTFT um **20–33 %** senkt, ohne die Engine zu modifizieren.

### E7. Extraktive Kontextkompression auf Satzebene ohne LLM
Unser Ist-Stand nutzt eine einfache Anfrage-Term-Dichte-Heuristik zur Kürzung auf Satzfenster. Die Forschung bietet deutlich stärkere, **LLM-freie** Alternativen auf Encoder-Basis:
- **Provence** (`arXiv:2501.16214`, ICLR 2025, Naver Labs Europe): Formuliert Satz-Pruning als Sequence-Labeling in einem **DeBERTa-v3-Cross-Encoder**, der Reranking und Pruning in **einem einzigen Forward-Pass** vereint. Erreicht **~50 % Token-Reduktion** (übertrifft unser Gate ≤ 70 %) ohne Qualitätsverlust und beschleunigt das nachgelagerte LLM um bis zu **2×**.
- **RECOMP-extractive** (`arXiv:2310.04408`, ICLR 2024): Bi-Encoder-Satzselektion (Contriever); extrem leichtgewichtig auf CPU, erreicht bis zu 6 % Restlänge, verliert aber Cross-Attention-Kontext zwischen Sätzen.
- **LongLLMLingua** (`arXiv:2310.06839`, ACL 2024): Token-Level-Pruning (2×–6× Kompression), benötigt aber ein kleines kausales LM zur Perplexitätsberechnung – auf CPU deutlich langsamer als ein kleiner Bi-/Cross-Encoder und grammatikalisch fragiler für Deutsch.

**Grenze der Evidenz:** Provence basiert im Original auf englisch-zentriertem `DeBERTa-v3`. Für deutschsprachige Unternehmensdokumente ist noch ungeklärt, wie gut multilinguale/deutsche Cross-Encoder-Varianten (z. B. mDeBERTa-v3) beim Satz-Pruning abschneiden und wie hoch die CPU-Latenz für 20–50 Chunks auf Ryzen 5 3500U ist.

### E8. Token-Schätzung `ceil(UTF-8-Zeichen / 3,6)` für Deutsch
Petrov et al. (`arXiv:2305.15425`, NeurIPS 2023) und Ali et al. (`arXiv:2310.08754`, NAACL Findings 2024) belegen den „Tokenization Tax“ für Deutsch: Durch Komposita und Flexionsmorphologie benötigen englisch-zentrierte Tokenizer für Deutsch **30–50 % mehr Token** als für Englisch (Ali et al. messen bis zu **+68 % FLOPs/Wort**). Empirische Messungen zeigen für Llama-3 (128k Vocab), Qwen2.5 (151k Vocab) und Mistral typischerweise **1,5–1,8 Token/Wort** (vs. 1,2–1,3 im Englischen).

Bei einer durchschnittlichen deutschen Wortlänge von ~6–6,5 Zeichen (inkl. Leerzeichen) entspricht eine Fertility von 1,6–1,8 etwa **3,3–4,0 Zeichen/Token** – bei Fachtexten mit vielen Komposita, Paragrafenzeichen (§), Zahlen und Tabellen sinkt der Wert jedoch oft auf **2,8–3,4 Zeichen/Token**. Die Formel `ceil(UTF-8-Zeichen / 3,6)` unterschätzt daher bei technischen/juristischen deutschen Texten die echte Tokenzahl tendenziell um **10–20 %**. Da Rust-Bindings für HuggingFace `tokenizers` (oder `tiktoken-rs`) extrem schnell sind (< 1 ms für 50 Chunks), ist eine exakte Zählung oder zumindest ein konservativerer Sicherheitsfaktor (`3,2`) vorzuziehen.

---

### Block F: Graph-gestütztes Retrieval

### 2.1 Stand der Forschung

1. **Differenzierung nach Query-Typen (F1):**
   Die erste Welle von Graph-RAG-Systemen – insbesondere Microsofts **GraphRAG** (`arXiv:2404.16130`), **HippoRAG** (`arXiv:2405.14831`) und **LightRAG** (`arXiv:2410.05779`) – zeigte deutliche Gewinne auf spezialisierten Aufgaben: GraphRAG bei globalen, korpusweiten Zusammenfassungen (Query-Focused Summarization via Leiden-Communities), HippoRAG bei Multi-Hop-QA (2WikiMultiHopQA, MuSiQue) via Personalized PageRank (PPR) und LightRAG bei dual-level (lokal + global) Abfragen mit deutlich geringeren Query-Kosten als GraphRAG.
   
   Systematische, unabhängige Re-Evaluationen aus 2025 – namentlich **RAG vs. GraphRAG** (`arXiv:2502.11371`) und **GraphRAG-Bench** (`arXiv:2506.05690`) – korrigieren jedoch den Hype:
   - Bei **Single-Hop- und detailorientierten Faktenfragen** schneidet klassisches Vector-/Hybrid-RAG konsistent **gleich gut oder besser** ab als GraphRAG-Varianten. Graph-Traversierung zieht irrelevante Nachbarknoten in den Kontext und senkt die Präzision.
   - **HippoRAG 2** (`arXiv:2502.14802`, ICML 2025) adressiert genau diese Schwäche, indem Passage-Knoten direkt und dicht in den PPR-Graph integriert werden. Dadurch fällt die Leistung bei einfachen Faktenfragen (NaturalQuestions, PopQA) nicht mehr ab, während bei Multi-Hop-Tasks ~+7 % F1 gegenüber reinen Embedding-Baselines (z. B. NV-Embed-v2) gewonnen werden.
   - **Bestätigung des Ist-Stands:** Dass Block F den Graph standardmäßig deaktiviert und auf Leiden/Louvain sowie Community-Summaries verzichtet, entspricht exakt dem aktuellen Forschungsstand für lokale Unternehmenssuche mit Fokus auf Fakten- und Dokumenten-Retrieval.

2. **Graph-Konstruktion: SLMs vs. LLM-freie Ansätze (F2):**
   Die größte Hürde von GraphRAG ist die sogenannte „LLM Tax“ beim Indexing. Selbst mit GPT-3.5 kostet HippoRAG ~$15 und ~60 Minuten für $10^4$ Passagen. Auf $10^6$ Chunks skaliert dies auf hunderte Stunden selbst mit GPU; auf einer 4C/8T-CPU (Ryzen 5 3500U) ist LLM-basierte Tripel-Extraktion (auch mit 3B–8B SLMs wie in **MiniRAG**, `arXiv:2501.06713`) praktisch ausgeschlossen. Zudem erreichen lokale 7B/8B-SLMs oft nur mäßige Tripel-F1-Werte (ca. 0,52–0,73) und produzieren Halluzinationen/Duplikate.
   
   Die Literatur 2025/2026 zeigt jedoch einen klaren Durchbruch bei **LLM-freien Graph-Konstruktionsverfahren**:
   - **Dependency-Parsing & NER (`arXiv:2507.03226`, CIKM 2025, SAP):** Nutzt `spaCy` (POS-Filterung, Dependency-Parsing) statt LLMs und erreicht **94 % der LLM-KG-Qualität** (61,87 % vs. 65,83 %) bei drastisch höherem CPU-Durchsatz.
   - **E²GraphRAG (`arXiv:2505.24226`):** Nutzt `spaCy` für den Entitätsgraphen und erreicht bis zu **10× schnelleres Indexing** als GraphRAG.
   - **LinearRAG (`arXiv:2510.10114`, ICLR 2026):** Verzichtet vollständig auf Relationsextraktion und baut einen relationenfreien **Tri-Graph** (Entitäten–Sätze–Passagen) mit **0 LLM-Tokens**, skaliert linear mit der Korpusgröße und schlägt HippoRAG auf 2WikiMultiHopQA (63,70 % vs. 59,90 % GPT-Acc).
   
   Für eine lokale Rust-Engine ist das **Tri-Graph-Prinzip** (Entität $\leftrightarrow$ Satz $\leftrightarrow$ Chunk ohne Relationsextraktion, kombiniert mit dem bereits vorhandenen CSR+Delta-Overlay und Forward-Push-PPR) der mit Abstand vielversprechendste Pfad.

3. **Fusion von PPR und RRF (F3):**
   PPR-Scores (stationäre Wahrscheinlichkeiten einer Random-Walk-Verteilung) und BM25-/Cosine-Scores liegen auf völlig unterschiedlichen Skalen und Verteilungen. Eine lineare Score-Interpolation ($\lambda \cdot s_{\text{dense}} + (1-\lambda) \cdot s_{\text{PPR}}$) ist daher instabil und erfordert aufwendige Normalisierung. **Reciprocal Rank Fusion (RRF)** mit $k=60$ umgeht dies durch reine Rang-Aggregation. In der Praxis wird häufig **Weighted RRF** ($\sum_m \frac{w_m}{k + \text{rank}_m(d)}$) eingesetzt, um dem Graph-Kanal bei allgemeinen Queries ein konservatives Gewicht zu geben. Ein empirisch universelles Gewicht (wie `0,35`) existiert in der Literatur jedoch nicht; es hängt stark vom Anteil der Multi-Hop-Queries und der Graph-Dichte ab.

### 2.2 Widersprüche und Grenzen der Evidenz
- **Fehlende starke Hybrid+Reranker-Baselines:** Viele GraphRAG-Paper vergleichen sich gegen „Naive RAG“ (reine Vektorsuche ohne BM25 und ohne Cross-Encoder-Reranker). Der tatsächliche Zugewinn über ein starkes Hybrid-System (BM25 + Dense + Cross-Encoder) ist in der Literatur deutlich kleiner als in den Originalpapern suggeriert und oft unter der Schwelle von $+0{,}02$ nDCG@10 bei gemischten Queries.
- **Englisch-Bias:** Nahezu alle Benchmarks (MuSiQue, 2WikiMQA, HotpotQA, GraphRAG-Bench) sind englischsprachig. Für deutsche Unternehmensdokumente (Komposita, Fachbegriffe, geringere NER-Qualität leichter Modelle) fehlen belastbare GraphRAG-Benchmarks.
- **LLM-as-a-Judge-Bias:** `arXiv:2502.11371` weist explizit auf Position-Bias und mangelnde Trennung von Retrieval- und Generierungsqualität in vielen GraphRAG-Evaluationen hin.

---

### Block G: Agentengedächtnis, Zeit und Aktualität

### G1: LoCoMo & LongMemEval – Granularität und Diagnose des 0,0045-Problems
- **Stand der Forschung:** Sowohl *LongMemEval* (`2410.10813`, ICLR 2025) als auch *LoCoMo* (`2402.17753`, ACL 2024) trennen konzeptionell zwischen **Retrieval-Evaluation** (Recall@k, NDCG@k auf den Gold-Evidenz-Einheiten) und **End-to-End-QA-Evaluation** (LLM-as-a-Judge Accuracy). In LongMemEval Table 9 zeigt sich konsistent, dass **Session-Granularität** deutlich höhere Recall@5/10-Werte liefert als **Round/Turn-Granularität** (z. B. BM25: 0,634 vs. 0,472 bei R@5; Contriever: 0,723 vs. 0,589 bei R@5), weil einzelne Turns oft Pronomen oder fragmentierten Kontext ohne eigenständige Semantik enthalten.
- **Diagnose des Ist-Stand-Problems (LoCoMo R@5 = 0,0045, MRR = 0,0022 vs. LongMemEval_s Acc = 0,786):** Ein Recall@5 von 0,0045 ist um zwei Größenordnungen niedriger als selbst ein einfacher BM25-Baseline-Retriever auf LoCoMo. Mögliche Ursachen in der eigenen Evaluations-Pipeline:
  1. **ID-Granularitäts-Mismatch:** LoCoMo annotiert Gold-Evidenz über `dia_id` (z. B. `D1:3` für Session 1, Turn 3). Wenn der Index auf Session- oder Chunk-Ebene indiziert, der Evaluator aber exakten String-Match auf `dia_id` prüft (oder umgekehrt), schlägt fast jeder Treffer fehl.
  2. **Globales Pooling statt Per-Conversation-Retrieval:** LoCoMo besteht aus langen, unabhängigen Konversationen. Standard-Evaluationen (z. B. Mem0 `2504.19413`, A-Mem `2502.12110`) indizieren und suchen **pro Konversation**, nicht über einen gepoolten Index mit fremden Konversationen.
  3. **Tokenisierungs-/Sprach-Mismatch:** Falls ein deutsch-optimierter Stemmer/Tokenizer auf englische LoCoMo-Dialoge angewendet wird, sinkt BM25, erklärt aber allein nicht 0,0045 (bei Hybrid mit Dense wäre R@5 trotzdem > 0,30).

### G2: Veraltete & widersprüchliche Fakten in Gedächtnissystemen
- **Stand der Forschung:** Die Surveys *A Survey on the Memory Mechanism of Large Language Model based Agents* (`2404.13501`, ACM TOIS) und *Memory in the Age of AI Agents* (`2512.13564`) klassifizieren Gedächtnisoperationen in Bildung (Formation), Evolution (Update/Forgetting) und Abruf (Retrieval). Für widersprüchliche Fakten haben sich drei Paradigmen herausgebildet:
  1. **Deterministische bitemporale Invalidierung (Zep/Graphiti `2501.13956`):** Alte Faktenkanten werden nicht gelöscht, sondern mit einem End-Zeitstempel invalidiert. Beim Standard-Retrieval werden nur aktuell gültige Kanten berücksichtigt; historische Zustände bleiben abfragbar.
  2. **LLM-gesteuerte CRUD-Konsolidierung (Mem0 `2504.19413`, MemGPT/Letta `2310.08560`):** Ein LLM entscheidet beim Schreiben über `ADD`/`UPDATE`/`DELETE`/`NOOP` bzw. `core_memory_replace`.
  3. **Graph-/Hierarchie-Evolution (A-Mem `2502.12110`, MemoryOS `2506.06326`):** Selbstorganisierende Notizen (Zettelkasten) oder OS-Paging (STM → MTM → LPM).
- **Widersprüche & Grenzen:** Zeitgewichtetes Ranking (Decay/Recency-Boost) wird in der Literatur nur als Notbehelf für Add-Only-Pipelines betrachtet, weil es bei Fakten-Updates versagt: Ein älteres Dokument mit exaktem Keyword-Match schlägt oft das neuere Dokument mit leicht anderer Formulierung, oder beide landen im Top-k und erzeugen Konflikte. **Der Ist-Stand (`SUPERSEDES` vor Top-k ausblenden, aber historisch abrufbar) ist dem reinen Zeit-Decay überlegen und vermeidet gleichzeitig den hohen LLM-Write-Overhead von Mem0/A-Mem, der auf einer CPU-only-Maschine nicht tragbar wäre.**

### G3: Bitemporale Modelle & Stichtagsfragen
- **Stand der Forschung:** Bitemporale Datenbanken trennen **Valid Time** (fachliche Gültigkeit in der realen Welt: `valid_from`/`valid_to`) und **Transaction Time** (System-/Commit-Zeit: `as_of`). *Zep/Graphiti* (`2501.13956`) überträgt dies auf Agenten-Wissensgraphen. Im Bereich Temporal RAG adressieren *MRAG / TempRAGEval* (`2412.15540`, EMNLP 2025 Findings), *T-GRAG* (`2508.01680`) und *TG-RAG* (`2510.13590`) zeitliche Konflikte durch zeitgestempelte Graphen und modulare zeitbewusste Retriever.
- **Grenzen der Evidenz:** Die meisten akademischen Temporal-RAG-Benchmarks (TimeQA, TempRAGEval) basieren auf englischer Wikipedia oder Nachrichten-Korpora und testen primär *Valid Time* (historische Ereignisse), selten jedoch **echte bitemporale Unternehmens-Stichtagsfragen** (z. B. „Welche Fassung der Betriebsvereinbarung war am 01.06.2024 gültig, und wann wurde sie rückwirkend geändert?“). Das vorhandene Rust-Schema (`as_of` + `valid_from`/`valid_to`) ist architektonisch bereits vollständiger als die meisten RAG-Systeme.

### G4: Unbeantwortbare Fragen & Retrieval-Abstention
- **Stand der Forschung:** *Sufficient Context* (`2411.06037`) und *AbstentionBench* (`2506.09038`) belegen, dass selbst starke LLMs bei unzureichendem Kontext häufig halluzinieren statt zu abstrahieren/abzulehnen. *Adaptive-RAG* (`2403.14403`) nutzt einen Query-Komplexitäts-Klassifikator für Pre-Retrieval-Routing. Für das reine Retrieval-Layer (ohne LLM-Judge) zeigt *The Magnitude Mirage* (`2609.15578`), dass **absolute Score-Schwellen** (z. B. `cosine > 0.75`) systematisch versagen, weil Dense-Retriever semantisch ähnliche, aber inhaltlich irrelevante Dokumente hoch bewerten. **Post-Retrieval-QPP auf der Score-Verteilung** (Score-Gap $s_1 - s_k$, Varianz, Dichte) liefert bis zu +0,16 AUROC-Gewinn bei praktisch null Rechenkosten.
- **Widerspruch zum Ist-Stand:** Abstention-Signale wurden im Ist-Stand verworfen. Für ein Goldset mit ≥ 20 % unbeantwortbaren Fragen ist das Fehlen eines leichtgewichtigen QPP-Abstention-Signals ein direktes Qualitätsrisiko. Da Verteilungs-QPP in Rust rein arithmetisch über die Top-k-Scores läuft, verletzt es keine CPU/RAM-Randbedingung.

### G5: Near-Duplicate-Erkennung bei Vertragsversionen
- **Stand der Forschung:** *SemDeDup* (`2303.09540`) zeigt starke Datenreduktion für Pre-Training-Korpora, ist aber nicht direkt auf juristische Retrieval-Indizes übertragbar. In RAG-Systemen führt Redundanz im Top-k zum **Recall-Diversity-Dilemma**: Mehrere fast identische Versionen eines Vertrags belegen die Top-5-Plätze und verdrängen andere relevante Klauseln oder Anlagen.
- **Grenzen der Evidenz:** Es fehlt an belastbaren arXiv-Benchmarks speziell für deutschsprachige Vertragsversionen mit minimalen Klauseländerungen. Destruktive MinHash-Deduplikation beim Indizieren ist für Verträge riskant (Verlust rechtlich relevanter Abweichungen). Die Kombination aus **expliziter Versionierung (`SUPERSEDES`)** für Vorgängerversionen und **Post-Retrieval-Diversifizierung/Gruppierung** (z. B. max. 1–2 Chunks pro Dokument-Familie oder leichtgewichtiges MMR) ist der sicherere Weg.

---

### Block H: Storage-Engine, Konsistenz und Absturzsicherheit

### H1 & H2: Crash-Konsistenz, Dateisysteme und WAL-Recovery
* **Stand der Forschung:** Die Arbeiten der UW–Madison-Gruppe (*All File Systems Are Not Created Equal*, OSDI 2014; *Can Applications Recover from fsync Failures?*, USENIX ATC 2020) belegen, dass POSIX-Dateisysteme keine einheitlichen Persistenz- oder Ordering-Garantien liefern. Selbst wenn eine Datei via `fsync(fd)` synchronisiert wurde, garantiert dies **nicht**, dass der zugehörige Verzeichniseintrag nach einem `create` oder `rename` persistent ist. Das kanonische Protokoll für atomare Manifest- oder SST-Updates lautet daher zwingend: `write(tmp)` → `fsync(tmp)` → `rename(tmp, target)` → `fsync(parent_dir)`.
* **Plattform-Spezifika (ext4 vs. APFS vs. NTFS):**
  * **Linux / ext4:** `fsync(file)` + `fsync(dir)` sind zwingend. Bei `fsync`-Fehlern (`EIO`) löscht der Linux-Kernel das Dirty-Bit der betroffenen Page-Cache-Seiten; ein nachfolgendes `fsync()` meldet fälschlich Erfolg (*fsyncgate*). Die einzig sichere Reaktion ist der sofortige Abbruch (Fatal Error / Panic / Read-Only-Mode) mit anschließendem Recovery ab letztem validen Checkpoint.
  * **macOS / APFS:** Standard-`fsync()` flusht nicht zuverlässig den flüchtigen Schreibcache des Laufwerks. Eingebettete DBs (wie SQLite) nutzen daher `fcntl(fd, F_FULLFSYNC)`.
  * **Windows / NTFS:** Haltbarkeit wird über `FlushFileBuffers` erzwungen; NTFS loggt Metadaten-Updates (inkl. Renames) im `$LogFile`, bietet aber kein portables POSIX-Verzeichnis-`fsync` im gleichen Sinn (und TxF ist deprecated).
* **Torn Writes & 3-stufiges WAL-Ende:** Die Unterscheidung zwischen einem **abgeschnittenen/torn Ende** (durch Stromausfall während des letzten Appends) und **Korruption in der Mitte** (Medienfehler/Bitrot) ist in LevelDB, RocksDB (`kTolerateCorruptedTailRecords` vs. `kAbsoluteConsistency`) und SQLite (kumulative Checksumme) etabliert. Unser bestehendes Format (CRC32C bzw. AES-256-GCM-SIV je Frame + 3-stufige Klassifikation Torn/Ambiguous/Corrupt) liegt voll auf dem Stand der Technik.
* **Grenzen der Evidenz:** Neuere Arbeiten (2023–2025, z. B. *WOLVES* oder *DepSynth*) fokussieren stark auf NVMe/PMEM oder Kernel-FS-Synthese; empirische Crash-Studien speziell für aktuelle APFS- und NTFS-Versionen auf Consumer-NVMe/SATA-SSDs sind in der akademischen Literatur deutlich seltener als Linux-ext4-Studien.

### H3: Transaktionale Konsistenz über Vektor-, Volltext- und KV-Index
* **Stand der Forschung:** In verteilten Vektor-Datenbanken wie **Manu/Milvus** (`arXiv:2206.13843`, PVLDB 2022) wird Konsistenz über einen zentralen Log-Broker (WAL/Binlog) und periodische **Time-Ticks** (Watermarks) hergestellt, kombiniert mit MVCC für Time-Travel und Delta-Konsistenz. **VBASE** (OSDI 2023) zeigt, wie Vektor- und relationale Indizes in PostgreSQL über *Relaxed Monotonicity* integriert werden können, ohne starre Top-K-Grenzen raten zu müssen.
* **Widersprüche & Grenzen der Evidenz:** Ein zentraler Widerspruch besteht zwischen **starker Snapshot-Isolation (ACID)** und den **inkrementellen Graph-Updates** von ANN-Indizes (wie HNSW): Während unsere einheitliche Sichtbarkeitstabelle (`ins_seq`, `ret_seq`) logisch eine exakte gemeinsame MVCC-Zeitachse über Vektor-, Volltext- und Filter-Index herstellt (und damit für eingebettete Single-Writer-Engines deutlich stärker und einfacher ist als Manu's Delta-Konsistenz), bleibt in der Literatur bislang **ungeklärt**, wie sich hohe Lösch-/Update-Raten bei MVCC-Versionierung auf die Graph-Konnektivität (Recall-Degradation) und die 2-Phasen-Compaction auswirken.

### H4 & H5: LSM-Range-Scans, Point-Lookups, Open/Close und Tombstone-Compaction
* **Einordnung unserer gemessenen Lücken (`range_scan` 3,83×, `lsm_open_close` 50,5 ms, SST-Punktzugriff 9,4 µs):**
  * **Range-Scans (3,83× langsamer als `redb`):** B-Bäume (`redb`) traversieren verlinkte Blattseiten sequenziell ohne Multi-Way-Merge. In LSM-Bäumen kosten überlappende Runs (insbesondere L0) CPU-Zeit im Merge-Heap und unnötige SST-Seeks. **REMIX** (`arXiv:2101.10375`, FAST 2021) adressiert genau dies durch eine globale sortierte Sicht für vergleichsfreie Scans. Für kurze/leere Range-Scans eliminieren moderne **Range-Filter** — von **SuRF** (SIGMOD 2018) und **Rosetta** (SIGMOD 2020) bis zu **Grafite** (`arXiv:2311.15380`, 2023), **Oasis** (PVLDB 2024), **Memento Filter** (`arXiv:2408.05625`, 2024) und **GRF** (SIGMOD 2024, 1 Probe pro Query) — unnötige Disk-I/Os.
  * **Key-Value-Separation (WiscKey, FAST 2016):** Senkt Write-Amplification und beschleunigt Scans bei **großen Values (>4 KB)** um bis zu 8,4×, verschlechtert aber bei **kleinen Values** die Range-Scan-Lokalität durch Random-I/O im vLog, sofern kein aggressives paralleles SSD-Prefetching stattfindet.
  * **Ungecachter SST-Punktzugriff (9,4 µs vs. Ziel 2 µs) & `lsm_open_close` (50,5 ms vs. Ziel 5 ms):** Bei `mmap` auf ext4 deuten 9,4 µs auf Page-Faults/TLB-Misses, Block-Dekompression oder mehrfache Index-/Filter-Probes hin; 50,5 ms Open/Close deuten auf synchrones Laden aller SST-Footer/Bloom-Filter oder `fsync`-Aufrufe beim Schließen hin (1 `fsync` ≈ 5,8 ms!). Lazy-Loading von SST-Metadaten + Verzicht auf unnötige `fsync`s bei sauberem Read-Only-Close sind hier die naheliegenden Hebel.
  * **Tombstone-Compaction (H5):** **Lethe** (`arXiv:2006.04777`, SIGMOD 2020) zeigt, dass rein größenbasierte Compaction-Trigger bei Delete-heavy-Workloads versagen und durch altersbasierte ($D_{th}$/TTL) sowie Tombstone-Dichte-Trigger ergänzt werden müssen. **GLORAN** (`arXiv:2511.06061`, 2025) warnt zudem vor naiven Range-Tombstones (>30 % Latenzanstieg bei Punktzugriffen schon ab 1 % Range-Deletes).

### H6: SIEVE vs. S3-FIFO, LRU und CLOCK bei kleinen Caches
* **Stand der Forschung:** Sowohl **SIEVE** (NSDI 2024) als auch **S3-FIFO** (SOSP 2023) belegen auf tausenden realen Traces, dass *Lazy Promotion* + *Quick Demotion* komplexere Algorithmen (ARC, LIRS) und LRU/CLOCK schlagen — gerade bei kleinen Cache-Größen, weil One-Hit-Wonder den heißen Working-Set nicht verdrängen. Zudem ist der Hit-Path bei SIEVE lock-frei (nur ein Visited-Bit setzen), was auf 4C/8T (Ryzen 5 3500U) ideale Skalierung liefert.
* **Grenzen der Evidenz:** Die meisten veröffentlichten Traces stammen aus Web-/CDN- und Key-Value-Caches (Meta, Twitter). Für **Posting-Listen-Caches** (variable, teils große Objekte mit sequenziellem Scan-Anteil) kann **S3-FIFO** durch die explizite 10-%-Small-Queue eine noch bessere Scan-Resistenz als SIEVE bieten; das muss empirisch auf unseren Workloads gemessen werden.

### H7 & H8: Tail-Latency-Kontrolle (p99 ≤ 2×) und Deterministisches Testen (DST)
* **Tail Latency (H7):** **SILK** (ATC 2019), **ADOC** (FAST 2023) und **vLSM** (`arXiv:2407.15581`, 2024) zeigen übereinstimmend, dass statische L0-Write-Stalls p99-Latenzen zerstören. Auf einem 4C/8T-System mit SATA/NVMe SSD ist die Kombination aus **Compaction-I/O-Rate-Limiting (Token Bucket)**, **L0→L1-Priorisierung** und **Compaction-Preemption** bei aktiven Vordergrund-Queries der effektivste Weg, p99 ≤ 2× Leerlauf zu halten.
* **Testing (H8):** **FoundationDB** (SIGMOD 2021) und **CrashMonkey** (`arXiv:1810.02904`, OSDI 2018) zeigen, dass Crash- und Concurrency-Bugs nur durch systematische, deterministische Simulation zuverlässig gefunden werden. In Rust bietet die Kombination aus **Loom/Shuttle** (Concurrency-Model-Checking) und einem eigenen **VFS-Trait für DST** (virtuelle Uhr, deterministischer RNG, Injektion von Torn Writes, Reordering vor `fsync` und `EIO` bei `fsync`) ein hervorragendes Kosten-Nutzen-Verhältnis.

---

### Block I: Löschen, Privatsphäre und Informationslecks

### I1. Sicheres Löschen auf SSDs, LSM-Trees und Krypto-Shredding
* **Stand der Forschung:**
  * **SSDs & FTL:** Das Grundlagenwerk von **Wei et al. (FAST '11)** bewies durch physisches Auslesen von Flash-Chips, dass dateibasiertes Überschreiben (analog zu G3 im Ist-Stand) auf SSDs wegen Out-of-Place-Writes, Wear-Leveling und Over-Provisioning vollständig versagt. **Reardon, Basin & Čapkun (IEEE S&P '13)** systematisierten sicheres Löschen über alle Abstraktionsschichten (User-Space, Dateisystem, Block-Layer, FTL) und zeigten, dass ohne Kontrolle über den FTL oder kryptografische Schlüsselvernichtung keine strikte Löschgarantie gegenüber physischen/forensischen Angreifern besteht. `TRIM`/`DISCARD` markiert LBAs lediglich asynchron als ungültig; die physische Block-Löschung erfolgt erst verzögert durch Garbage Collection.
  * **LSM-Strukturen:** In LSM-Engines (z. B. RocksDB) werden Löschungen als Tombstones angehängt und erst bei Compactions physisch entfernt. **Sarkar et al. (*Lethe*, SIGMOD '20)** zeigten, dass Standard-LSMs unbegrenzte Delete-Persistence-Latenzen haben (DSGVO-Art.-17-Risiko), und führten Delete-aware Compaction-Policies sowie ein *Weaved Data Layout* ein, das Löschfristen hart begrenzt und gleichzeitig Read-Throughput (1,17×–1,4×) und Space-Amplification (2,1×–9,8×) verbessert.
  * **Krypto-Shredding:** Krypto-Shredding ist physisch nachweislich überlegen, sobald Out-of-Place-Medien (SSDs, CoW-Dateisysteme wie APFS/Btrfs, Snapshots, Backups) im Einsatz sind. **Chakraborttii et al. (arXiv:2606.18497)** empfehlen explizit *Epoch Key Rotation* als Gegenmaßnahme für Vektorindizes.
* **Widersprüche & Grenzen:** Krypto-Shredding verschiebt das Löschproblem auf die Schlüssel-Datenbank (Key-Store): Werden feingranulare Keys (z. B. pro Dokument) in einer eigenen Datei auf derselben SSD gespeichert, unterliegt auch der Key-Store dem FTL-Wear-Leveling. Eine echte Überlegenheit entsteht erst durch kompakte, rotierende Epochen-Schlüssel (oder Key-Trees mit geringem Volumen), deren Überschreiben/Rotation deutlich seltener und gezielter kontrolliert werden kann, oder durch Hardware-SEDs/TPM-gestützte Key-Vernichtung. Im Ist-Stand der Engine (Krypto-Shredding verworfen, SSD-Reste/CoW explizit ausgeschlossen) ist G3 konsistent dokumentiert, aber gegenüber einem forensischen Disk-Angreifer nachweislich nicht ausreichend.

### I2. Informationslecks durch Embeddings (Inversion & Membership Inference)
* **Stand der Forschung:**
  * **Embedding-Inversion:** **Morris et al. (*Vec2Text*, arXiv:2310.06816, EMNLP '23)** widerlegten die Annahme, Dense Embeddings seien einweg-sicher. Durch iteratives Generieren und Re-Embedden rekonstruiert Vec2Text **92 %** von 32-Token-Sequenzen exakt und extrahiert Klarnamen aus medizinischen Notizen.
  * **Ghost Vectors nach Löschung:** **Chakraborttii et al. (arXiv:2606.18497)** zeigten 2026 konkret für HNSW-Vektordatenbanken, dass Soft-Deletes (Tombstone-Flags) die Rohvektoren in `index.bin` belassen. Ein Angreifer mit Storage-/Backup-Zugriff kann diese „Ghost Vectors“ auslesen und per Vec2Text zurück in lesbaren Text invertieren. Zudem erzeugen Ghost-Nodes strukturelle Timing-Seitenkanäle im HNSW-Graphen.
  * **Membership Inference (MIA):** **Anderson et al. (arXiv:2405.20446)** zeigten, dass Angreifer per Black-Box- und Gray-Box-Prompting feststellen können, ob ein bestimmter Text in einer RAG-Vektordatenbank liegt. **Choi et al. (arXiv:2505.22061, EMNLP '25 Findings)** nutzten die Beobachtung, dass MIA-Queries eine anomal hohe Ähnlichkeit zu genau *einem* Zieldokument aufweisen, um eine systemagnostische *Detect-and-Hide*-Abwehr zu bauen.
* **Grenzen der Evidenz:** Vec2Text erfordert typischerweise Zugriff auf das exakte Embedding-Modell (Black-Box-Query-Zugriff reicht für das Training des Correctors) und funktioniert am besten auf kurzen Chunks (32–64 Tokens); bei längeren Chunks (256–512 Tokens) sinkt die exakte Rekonstruktionsrate, semantische Inhalte und PII bleiben jedoch weiterhin stark gefährdet.

### I3. Seitenkanäle in ACL-gefilterten und mandantengetrennten Indizes
* **Stand der Forschung:**
  * **BM25-Scoring & Post-Filtering:** Aktuelle Forschung zu *Plaintext Recovery Against Post-Filtering Access Control* (arXiv:2608.11730 / 2608.12515, USENIX Security) demonstriert, dass Document-Level Security (DLS) mit Post-Filtering sowie globale BM25/TF-IDF-Statistiken (`df`, `N`) schwere Seitenkanäle öffnen: Über Score-Änderungen und Prefix-Expansion lassen sich nicht nur die Existenz, sondern ganze Terme und $n$-Gramme unzugänglicher Dokumente rekonstruieren.
  * **Multi-Tenant-RAG & Kollusion:** **Burnat (arXiv:2605.19847)** zeigte, dass Differential Privacy auf Account-Ebene in Multi-Tenant-HNSW-Indizes bei $k$ kolludierenden Accounts desselben Mandanten auf $\Theta(\sqrt{k}\,\varepsilon_{\text{acc}})$ degradiert.
  * **KV-Cache-Seitenkanäle:** **Sun et al. (*SpliceLeak*, arXiv:2606.21842)** wiesen nach, dass geteilte Non-Prefix-KV-Caches in RAG-Serving-Systemen über „Step-Wave“-Timing-Signaturen private Prompt-Längen und Tokens leaken.
* **Grenzen der Evidenz:** Bei striktem **Pre-Filtering** (separate Posting-Lists oder isolierte Indizes pro Mandant/ACL-Scope) und mandantenspezifischen `df`/`N`-Statistiken verschwinden die BM25-Statistik-Lecks vollständig; es verbleiben lediglich gröbere System-Timing-Kanäle (CPU-Cache, I/O-Contention).

### I4. Regelbasierte vs. ML-basierte PII-Erkennung für deutsche Texte
* **Stand der Forschung:**
  * **Regelbasierte Verfahren (Regex + Prüfziffern):** Für deterministisch strukturierte deutsche Identifikatoren (IBAN mit ISO-7064-Mod-97, Kreditkarten mit Luhn, deutsche Steuer-ID mit Mod-11) erreichen regelbasierte Verfahren extrem hohe Präzision (nahezu 100 % bei valider Prüfziffer) und deterministische Latenz (ideal für Rust/CPU-only). Für unstrukturierte PII (Personennamen, informelle Adressen, Organisationen) liegt der Recall jedoch nahe 0 %.
  * **ML/Transformer-Verfahren & das Deutsch-Problem:** Englisch-zentrierte PII-Detektoren verlieren auf nicht-englischen/deutschen Texten 40–60 % Recall. Gründe sind deutsche Substantiv-Großschreibung (hohe False-Positive-Rate bei generischem NER), Komposita und nationale ID-Formate. Neue mehrsprachige Benchmarks (2026: *REDACT*, *PIIBench*, *PII-TRACE*) adressieren dies erstmals systematisch, zeigen aber weiterhin starke Varianz (F1 ca. 0,60–0,85 je nach Domäne).
  * **Konsens:** Hybride Pipelines (Regex+Prüfziffern für strukturierte IDs + sprachspezifisches/multilinguales NER wie XLM-RoBERTa, GottBERT, Flair oder GLiNER für unstrukturierte Entitäten) sind der Stand der Technik.
* **Grenzen der Evidenz (ungeklärt):** Es fehlen öffentlich verifizierte, reproduzierbare Benchmarks speziell für **deutschsprachige Unternehmensdokumente** (Rechnungen, Verträge, Protokolle) unter **CPU-only-Latenzbudgets** (Ryzen 5 3500U).

### I5. Machine Unlearning für Retrieval- und RAG-Systeme
* **Stand der Forschung:**
  * **RAG-Unlearning:** **arXiv:2410.15267** (*When Machine Unlearning Meets RAG*, IEEE TDSC) formalisiert Verhaltens-Unlearning über die externe Wissensbasis als Constrained-Optimization-Problem (Sample- und Concept-Unlearning), was ohne Gewichts-Retraining auch für Closed-Source-LLMs funktioniert.
  * **Gelernte Indizes (Learned Indexes):** Erste experimentelle Analysen (*Machine Unlearning in Learned Databases*, 2023/2024) zeigen, dass neuronale Datenbankkomponenten (Learned Indexes, AQP) bei Löschungen Blindspots aufweisen, da gelöschte Schlüssel die gelernten Verteilungsfunktionen weiterhin beeinflussen.
  * **Fusionsgewichte (ungeklärt):** Für niedrigdimensionale, kalibrierte Fusionsgewichte (z. B. $\alpha$ für BM25 vs. Dense oder RRF-$k$) existiert in der Literatur bislang **keine** dedizierte Unlearning-Forschung. Theoretisch ist die Memorisierungskapazität einzelner Skalare extrem gering, sodass ein vollständiges Neukalibrieren nach größeren Löschwellen trivial und exakt ist.

---

### Block J: Sicherheit von RAG

### 2.1 Stand der Forschung

#### J1: Prompt-Trennung (Spotlighting, StruQ, SecAlign, Instruction Hierarchy)
Die Grundursache indirekter Prompt Injections (IPI / XPIA) ist architektonisch: Transformer-LLMs verarbeiten System-Prompts, Nutzerfragen und abgerufene RAG-Chunks als einen einzigen, flachen Token-Strom ohne native Trennung zwischen „Code“ (Instruktionen) und „Daten“ (Dokumente).
- **Eingangs-Transformationen (Spotlighting, Hines et al. 2024, `arXiv:2403.14720`):**
  - *Delimiting* (entspricht dem Ist-Stand mit zufälligen 16-Hex-Delimitern): Markiert nur Anfang und Ende eines Chunks. Zufällige Delimiter verhindern zwar triviales „Ausbrechen“ durch Erraten der Begrenzungszeichen, liefern dem LLM aber nur ein punktförmiges Signal. In Hines et al. sinkt die ASR dadurch etwa um die Hälfte (von $>50\%$ auf ca. $25\%$), bleibt aber verwundbar.
  - *Datamarking*: Ersetzt z. B. jedes Leerzeichen im abgerufenen Dokument durch ein spezielles Marker-Token (z. B. `^` oder ein seltenes Unicode-Zeichen). Dadurch erhält das LLM ein *kontinuierliches Provenance-Signal* auf jedem einzelnen Token des Chunks. Die ASR fällt auf **$<3\%$** (teils $<2\%$) bei nahezu unveränderter Antwortqualität auf Standard-NLP-Tasks (SQuAD, BoolQ).
  - *Encoding (Base64/ROT13)*: Senkt die ASR auf nahe **$0\%$**, erfordert aber ein sehr starkes Generator-LLM (z. B. GPT-4); kleinere oder lokale Modelle verlieren stark an Aufgabenqualität.
- **Modellseitige Ausrichtung (StruQ, SecAlign, Instruction Hierarchy):**
  - **StruQ** (`arXiv:2402.06363`, USENIX Security 2025) kombiniert ein strukturiertes Front-End mit spezialisiertem Instruction-Tuning und drückt die ASR nicht-optimierter Angriffe auf nahe $0\%$, bleibt aber anfällig für White-Box-Optimierungsangriffe (GCG).
  - **SecAlign** (`arXiv:2410.05451`, ACM CCS 2025) nutzt Preference Optimization (DPO-ähnlich) auf Paaren aus sicheren (Injection ignoriert) vs. unsicheren Antworten und senkt die ASR gegen optimierte Angriffe um mehr als den Faktor $4$ gegenüber StruQ (auf $<10\text{–}15\%$).
  - **Instruction Hierarchy** (`arXiv:2404.13208`, OpenAI) formalisiert die Prioritätsordnung $\text{System} \gg \text{User} \gg \text{Data/Tool Outputs}$ direkt im Training.

**Einordnung für die Rust-Engine:** Da die lokale Rust-Engine das nachgeschaltete LLM nicht trainiert, ist **Datamarking** (als optionales Upgrade über den bestehenden 16-Hex-Delimitern) der wirksamste, nahezu kostenlose Hebel auf Engine-Seite.

#### J2: Corpus-Poisoning auf Hybrid-Retrieval & billige Retrieval-Abwehr
- **Schwere der Bedrohung bei reinem Dense Retrieval:**
  - **Zhong et al. (EMNLP 2023)** zeigten, dass bereits 50 adversariale Passagen, die auf einem Datensatz optimiert wurden, out-of-domain über **$94\%$** der Anfragen in anderen Korpora kapern können.
  - **PoisonedRAG** (`arXiv:2402.07867`, USENIX Security 2025) demonstrierte, dass nur **5 vergiftete Dokumente** in einer Datenbank mit Millionen von Dokumenten genügen, um eine **ASR von 90–97%** zu erreichen. Gleichzeitig zeigen die Autoren, dass naive Abwehrmaßnahmen wie Perplexity-Filterung oder einfaches Paraphrasieren weitgehend wirkungslos sind.
  - **BadRAG** (`arXiv:2406.00083`) nutzt semantische Backdoor-Trigger mit nur ~10 Passagen (~0,04% des Korpus) und erreicht **98,2% Retrieval-Erfolg** bei normalen Antworten auf saubere Anfragen (Stealth).
- **Hybrid-Retrieval als günstige Erstlinien-Abwehr:**
  - Neuere Studien zeigen, dass die Kombination aus **BM25 (lexikalisch) + Dense Retrieval** rein dichte, gradientenoptimierte Angriffe stark ausbremst, da optimierte Embedding-Passagen die exakten Term-Frequenzen und IDF-Strukturen von BM25 verfehlen. Eine Fusion mit balanciertem oder BM25-freundlichem Gewicht ($\alpha \le 0{,}5$) wirkt als effektive, nahezu kostenlose Verteidigungsschicht.
  - *Grenze:* Gegen **Joint-Sparse+Dense-Angriffe** (gleichzeitige Optimierung auf Keywords und Embeddings) sinkt die Schutzwirkung, der Angriff wird aber deutlich teurer und auffälliger.
- **Billige Retrieval-Level-Abwehr für CPU-only Rust:**
  - **TrustRAG Stage 1 (`arXiv:2501.00879`):** Nutzt **K-Means-Clustering** auf den Embeddings der Top-$k$ abgerufenen Chunks. Da vergiftete Passagen (wie bei PoisonedRAG) künstlich auf denselben Ziel-Query-Vektor hin optimiert werden, bilden sie abnorm dichte Cluster im Embedding-Raum. Auf $k \le 20$ Vektoren ist K-Means in Rust in $< 1\text{ ms}$ auf der CPU berechenbar.
  - **RobustRAG (`arXiv:2405.15556`):** Bietet zertifizierbare Robustheit durch *Isolate-then-Aggregate* (jeder Chunk wird isoliert vom LLM verarbeitet und dann aggregiert), ist aber für lokale/latenzkritische Systeme wegen der $k$-fachen LLM-Aufrufe **zu teuer**.

#### J3: Leichtgewichtige Prompt-Injection-Detektoren & Falsch-Positiv-Raten
- **Over-Defense und Trigger-Word-Bias:**
  - Leichtgewichtige Encoder-Modelle (z. B. `deberta-v3-base-prompt-injection-v2`, Meta Prompt Guard) erreichen auf kuratierten Benchmarks oft $>99\%$ Accuracy, versagen aber in der Praxis durch **Shortcut-Learning**: Sie reagieren überempfindlich auf Wörter wie *„ignore“*, *„disregard“*, *„system“*, *„cancel“*.
  - Das **NotInject**-Benchmark (eingeführt mit **InjecGuard / PIGuard**, `arXiv:2410.22770`, ACL) zeigt, dass SOTA-Guardrails auf 339 harmlosen, aber trigger-wortreichen Texten auf **~60% Accuracy** abstürzen (FPR bis $>40\text{–}50\%$).
  - Im Unternehmensumfeld (IT-Handbücher, Compliance-Richtlinien, E-Mails, Verträge) sind Imperative und Meta-Anweisungen („Ignorieren Sie diesen Hinweis, falls…“, „Systemadministrator anweisen…“) völlig normal. Ein unkalibrierter DeBERTa-Detektor produziert hier massive Falsch-Positive.
- **Fortschritte:**
  - **PIGuard / InjecGuard** (`arXiv:2410.22770`) mindert Over-Defense durch MOF (*Mitigating Over-defense for Free*) ohne Einbußen bei der Erkennungsrate.
  - **DataSentinel** (`arXiv:2504.11358`, IEEE S&P) erreicht durch spieltheoretisches Minimax-Training eine **FPR $\le 1\%$** bei **FNR $< 7\%$**, setzt jedoch ein fine-getuntes LLM (via QLoRA) voraus – für eine eingebettete CPU-only Rust-Engine (Ryzen 5 3500U) bei $10^6$ Chunks ist das beim Ingest nicht praktikabel.

### 2.2 Widersprüche und Grenzen der Evidenz
1. **Englisch-Zentrierung:** Nahezu alle zitierten Benchmarks (BIPIA, NotInject, PoisonedRAG, BadRAG, Spotlighting) sind rein englischsprachig. Die Übertragbarkeit von Datamarking (Tokenisierung deutscher Komposita bei eingefügten Markern) und von englisch trainierten DeBERTa/PIGuard-Detektoren auf **deutschsprachige Unternehmensdokumente** ist empirisch ungeklärt.
2. **Statische Benchmarks vs. reale RAG-Pipelines:** Hohe Erkennungsraten auf isolierten Prompt-Injection-Sätzen (z. B. 50 Tokens) brechen oft ein, wenn die Injection in einem 500–1000-Token-Unternehmenschunk eingebettet ist (*Context Blindness*).
3. **Datamarking vs. Token-Budget:** Das Einfügen von Markern an jedem Leerzeichen erhöht die Token-Anzahl (oft $+30\%$ bis $+100\%$ je nach Tokenizer), was bei begrenztem Kontextfenster und deutscher Morphologie zu beachten ist.

---

### Block K: Evaluation und Messmethodik

### K1: Statistische Power, Query-Anzahl und das „+0,02 auf zwei Goldsets“-Kriterium
* **Stand der Forschung:** In der IR-Evaluation ist die Varianz zwischen Queries typischerweise deutlich größer als der Unterschied zwischen zwei Retrieval-Systemen. Tetsuya Sakai (SIGIR 2016; IRJ 2016) formalisierte die *Topic Set Size Design*-Methodik auf Basis von gepaarten Varianzen. Bei typischen nDCG@10-Standardabweichungen der gepaarten Differenzen ($\sigma_{\text{diff}} \approx 0{,}10\text{–}0{,}18$) erfordert ein zweiseitiger Test ($\alpha = 0{,}05$, Power $1-\beta = 0{,}80$) für $\Delta = 0{,}02$ nach der Näherung $n \approx (z_{1-\alpha/2} + z_{1-\beta})^2 \cdot (\sigma_{\text{diff}} / \Delta)^2 \approx 7{,}85 \cdot (\sigma_{\text{diff}} / 0{,}02)^2$ rund **200 Queries** (bei optimistischem $\sigma_{\text{diff}} = 0{,}10$) bis **> 600 Queries** (bei realistischem $\sigma_{\text{diff}} = 0{,}18$).
* **Wahl des Signifikanztests:** Smucker et al. (CIKM 2007), Urbano et al. (SIGIR 2019, > 500 Mio. p-Werte) und Ihemelandu & Ekstrand (`arXiv:2305.02461`, SIGIR 2023) zeigen konsistent, dass **Paired Randomization (Permutation) Test**, **Paired Bootstrap** und **Paired Student’s t-Test** die nominale Typ-I-Fehlerrate einhalten. **Wilcoxon Signed-Rank** und **Sign-Test** hingegen zeigen bei größeren Stichproben oder schiefen Verteilungen stark erhöhte Typ-I-Fehlerraten und sollten vermieden werden.
* **Bewertung des Ist-Stands und der Freigabe-Regel:**
  * Das aktuelle **Mini-Goldset (50 Queries)** und das geplante **Code-Repo-Goldset (60 Queries)** sind für $\Delta\text{nDCG@10} = 0{,}02$ deutlich unterpowert (hohes Risiko für Typ-II-Fehler und instabile Punktschätzungen).
  * Das geplante **Unternehmenskorpus-Goldset (≥ 200 Fragen)** liegt an der unteren Grenze für $\Delta = 0{,}02$, wobei **≥ 20 % unbeantwortbare Fragen** die effektive Anzahl der Queries mit positivem nDCG@10 weiter reduzieren (auf effektiv ≤ 160 beantwortbare Queries, sofern unbeantwortbare Fragen separat über Abstention/False-Positive-Rate bewertet werden).
  * Das Kriterium **„+0,02 auf zwei Goldsets“** ist statistisch nur dann haltbar, wenn es um **gepaarte Signifikanztests + 95-%-Bootstrap-Konfidenzintervalle** ergänzt wird (bzw. als Regression-Gate: *keine statistisch signifikante Verschlechterung um mehr als −0,02*).

### K2: Synthetische Queries & LLM-as-Judge (inkl. Dense-Bias und Deutsch)
* **Stand der Forschung:** Arbeiten wie Thomas et al. (`arXiv:2309.10621`), Rahmani et al. (`arXiv:2405.07767`, `arXiv:2408.08896`) und Upadhyay et al. (`arXiv:2406.06519`, `arXiv:2411.08275`) belegen, dass LLM-Judges (insbesondere GPT-4o im UMBRELA-Setup) **System-Rankings** sehr zuverlässig reproduzieren (Kendall’s $\tau \approx 0{,}82\text{–}0{,}89$). Im TREC 2024 RAG Track (77 Runs) zeigten automatische UMBRELA-Urteile eine sehr hohe Übereinstimmung mit manuellen NIST-Rankings.
* **Widersprüche und Grenzen:**
  * **Makro- vs. Mikro-Übereinstimmung:** Trotz hohem System-Ranking-$\tau$ liegt die Übereinstimmung auf Ebene einzelner Query-Dokument-Paare (Cohen’s $\kappa$) meist nur bei **0,32–0,53** (fair bis moderat). LLM-Judges neigen zu **Overrating** (weniger streng als menschliche Experten).
  * **Bias gegen BM25 / zugunsten von Dense & LLM-Rankern:** Rahmani et al. (`arXiv:2405.07767`) und Folgeanalysen zeigen, dass LLM-generierte Test-Collections Modelle bevorzugen, die ähnliche semantische/lexikalische Muster wie der Judge aufweisen (Self-Enhancement-/Modell-Bias). Das ist für hybride lokale Engines (BM25 + Dense) kritisch, da BM25 systematisch unterschätzt werden kann.
  * **Evidenzlücke Deutsch:** Für deutschsprachige Unternehmensdokumente (Komposita, Fachjargon, interne Abkürzungen) und insbesondere für die Bewertung von **≥ 20 % unbeantwortbaren Fragen** fehlen bislang belastbare arXiv-Benchmarks zu LLM-as-Judge-Bias. Daher bleibt dieser Teil **ungeklärt** und erfordert eine eigene Human-Audit-Kalibrierung.

### K3: ANN-Recall unter Filterung und Löschung
* **Stand der Forschung:**
  * **Filterung (FANNS):** Shi et al. (`arXiv:2509.07789`, FANNBench) zeigen an 10 Algorithmen und bis zu 10 Mio. Vektoren über Selektivitäten von **0,1 % bis 100 %**, dass Filter-Selektivität und Attribut-Vektor-Korrelation das Verhalten von *Pre-Filtering*, *Post-Filtering* und *Hybrid-Filtering* fundamental verändern. Zufallsvektoren (synthetische uniforme Vektoren) bilden reale semantische Cluster und deren Korrelation mit Metadaten (z. B. Abteilung, Dokumenttyp, Datum) nicht ab und führen zu irreführenden Benchmark-Ergebnissen.
  * **Löschungen:** Xiao et al. (`arXiv:2407.07871`) identifizieren das **„Unreachable Points Phenomenon“** in HNSW: Durch wiederholte Löschungen und Updates verlieren lebende Knoten eingehende Kanten und werden für die Greedy-Suche unerreichbar, was den Recall progressiv verschlechtert.
* **Korrekte Ground-Truth-Methodik:** Nach jedem Lösch- oder Update-Zyklus muss die Ground Truth per **exaktem k-NN (Brute-Force)** ausschließlich über die Menge $D_{\text{alive}} \cap D_{\text{filter}(q)}$ berechnet werden. Soft-Deleted-Vektoren dürfen weder in der Ground Truth erscheinen noch als gültige Treffer gezählt werden (auch wenn sie intern noch als Routing-Knoten im Graphen liegen).

### K4: Latenz-Benchmarks auf Laptops (Ryzen 5 3500U, Tail-Latenz)
* **Stand der Forschung:**
  * **Systematischer Mess-Bias:** Mytkowicz et al. (ASPLOS 2009) zeigten, dass triviale Umgebungsfaktoren (z. B. Environment-Variablen, Link-Order, Speicherlayout) signifikante Schein-Speedups erzeugen können.
  * **Statistische Wiederholungsplanung:** Kalibera & Jones (ISMM 2013) fordern hierarchische Messungen (mehrere Prozess-Starts × Iterationen) und Konfidenzintervalle statt nur eines einzelnen CV-Werts.
  * **Laptop-spezifisches Throttling (DVFS / STAPM):** Auf einer 15W-Laptop-CPU wie dem **Ryzen 5 3500U** sinkt der Takt unter Dauerlast (STAPM-Limit / Thermal Throttling) oft schon **unterhalb von 85 °C** deutlich ab (Burst-Takt vs. Sustained-Takt). Die bestehende Regel `Temp < 85 °C` verhindert zwar extremes Not-Throttling, **nicht aber reguläres Power-Limit-Throttling (DVFS)**.
  * **Coordinated Omission:** Nach Gil Tene verfälschen naive Closed-Loop-Schleifen (Query senden → warten → nächste Query) die Tail-Latenzen (`p95`, `p99`), weil Stalls (z. B. OS-Jitter, Compaction, Page-Faults) die Messrate drosseln. Abhilfe schaffen **Open-Loop-Lastgeneratoren** (fester Ziel-Ankunftstakt) und **HdrHistogram**.

### K5: End-to-End-RAG-Metriken und Korrelation mit Retrieval-Metriken
* **Stand der Forschung:**
  * **Schwache Korrelation klassischer IR-Metriken:** Salemi & Zamani (`arXiv:2404.13781`, SIGIR 2024, **eRAG**) belegen, dass klassische Retrieval-Metriken (nDCG, MRR, Recall auf statischen Qrels) nur schwach mit der tatsächlichen End-to-End-RAG-Antwortqualität korrelieren. Durch Bewertung einzelner abgerufener Dokumente über ihre tatsächliche Downstream-LLM-Nützlichkeit verbessert eRAG die Korrelation (Kendall’s $\tau$) um **+0,168 bis +0,494** bei bis zu **50× weniger GPU-Speicher** und **2,468× höherer Geschwindigkeit** gegenüber voller End-to-End-Evaluation.
  * **RAGAS & ARES:** RAGAS (`arXiv:2309.15217`) etablierte die referenzfreie Zerlegung in *Context Relevance*, *Faithfulness* und *Answer Relevance*. ARES (`arXiv:2311.09476`) erweitert dies um feingetunte Lightweight-Judges und **Prediction-Powered Inference (PPI)** mit einer kleinen menschlichen Validierungsstichprobe, um statistisch valide Konfidenzintervalle zu garantieren.
* **Grenzen der Evidenz:** Hoher Recall/nDCG schützt nicht vor **Unfaithfulness** (Halluzination aus parametrischem Wissen). Umgekehrt korreliert **Context Precision** (wenig irrelevante Distraktor-Chunks im Kontextfenster) am stärksten mit Faithfulness.

---


---

## 4. Experimentplan für alle als „ungeklärt“ markierten Fragen

### Block A: Rangfusion und Kalibrierung

### Experiment E-A2: Konvexe Kombination (CC) vs. RRF (`k`-Sensitivität) im 3-Signal-Setup
* **Hypothese:** Eine konvexe Kombination (Min-Max- oder Z-Score-normalisierte Scores) sowie RRF mit kleinerem `k` (z. B. `k ∈ {10, 20}`) beheben den Recall@1-Verlust gegenüber reinem Dense Retrieval und erreichen **≥ +0,02 nDCG@10** gegenüber dem aktuellen Default (`RRF k=60, w_vec=1,0, w_text=0,65, w_graph=0,35`).
* **Datensatz:** Beide internen Goldsets (deutschsprachige Unternehmensdokumente), jeweils mit 5-Fold Cross-Validation (mind. 50–100 Queries pro Goldset, um Overfitting auszuschließen).
* **Varianten:**
  1. Baseline: Ist-Stand (`RRF k=60`, `w=[1.0, 0.65, 0.35]`) & reines Dense Retrieval.
  2. RRF-Grid: `k ∈ {5, 10, 20, 40, 60}`, Poolgröße `50, 100, 200`.
  3. CC-MinMax & CC-ZScore: Grid-Search über `(w_vec, w_text, w_graph)` mit $\sum w_i = 1$ (Schrittweite 0,05).
* **Metriken:** Primär `nDCG@10`, sekundär `Recall@1`, `Recall@10`, `p50/p99` Fusionslatenz (Ziel: < 0,2 ms).
* **Abbruchkriterium / Entscheidung:** Standard wird nur geändert, wenn die beste Variante **≥ +0,02 nDCG@10 auf beiden Goldsets** gegenüber der aktuellen Baseline erreicht UND `Recall@1 ≥ Dense-only`.
* **Erwartete Effektgröße:** +0,02 bis +0,04 nDCG@10 und +4 bis +6 Prozentpunkte Recall@1 gegenüber RRF `k=60`.

### Experiment E-A4: Training-freie IDF-basierte Query-Adaptive Fusion (QARF-inspiriert)
* **Hypothese:** Eine leichte, training-freie Anpassung des BM25-Gewichts anhand der mittleren/maximalen Corpus-IDF der Query-Terme (höheres `w_text` bei seltenen Begriffen, Paragrafen, Aktenzeichen; höheres `w_vec` bei konzeptuellen Queries) steigert `nDCG@10` gegenüber statischer CC/RRF um **≥ +0,02** bei < 0,1 ms CPU-Overhead.
* **Datensatz:** Beide internen Goldsets, stratifiziert nach Query-Typ (exakte Fachbegriffe/Paragrafen vs. konzeptuelle Fragen).
* **Metriken:** `nDCG@10` (gesamt und pro Stratum), `Recall@1`, CPU-Overhead in µs.
* **Abbruchkriterium:** Abbruch bzw. nicht als Default übernehmen, wenn der Gewinn gegenüber statischer kalibrierter CC unter +0,02 nDCG@10 auf mindestens einem Goldset liegt oder der Latenz-Overhead > 0,5 ms beträgt.
* **Erwartete Effektgröße:** +0,01 bis +0,03 nDCG@10 (stärker auf gemischten Enterprise-Queries mit vielen Paragrafen/IDs).

---

### Block B: Vektorindex, Quantisierung und Löschen

### Experiment E-B7: mmap-Kaltstart & Page-Cache-Verhalten auf Zielhardware (Ryzen 5 3500U)
1. **Ziel:** Verifizieren, ob Kaltstart $\le 1\text{ s}$ und p99-Query-Latenz bei $100\text{k}$ und $1\text{M} \times 384$d (SQ8 + HNSW) unter kaltem OS-Seitencache eingehalten werden.
2. **Setup:** Linux `echo 3 > /proc/sys/vm/drop_caches` vor jedem Lauf. Vergleiche 3 Modi:
   - (A) Reines `mmap()` ohne `madvise` (Baseline)
   - (B) `mmap()` + `MADV_WILLNEED` auf gesamtem Snapshot (für 100k)
   - (C) `mmap()` + `MADV_WILLNEED` nur auf Upper Layers + Entry Points, `MADV_RANDOM` auf Layer 0 (für 1M)
3. **Metriken:** Zeit bis zum ersten Query-Ergebnis (Cold-Start), p50/p95/p99 der ersten 100 Queries, Major Page Faults (`getrusage`), RSS (`VmRSS`).

### Experiment E-B8: Kalibrierung der Rebuild-Schwelle & 2-Hop-Repair-Stabilität
1. **Ziel:** Exakte Bestimmung von $\theta_{\text{del}}$ und Verifikation von Recall@10 $\ge 0{,}93$ unter 10–50 % Löschungen (uniform vs. geclustert) auf realen Text-Embeddings (z. B. 100k Chunks, 384d).
2. **Setup:** Vergleiche:
   - (A) Aktuelles `partial_rebuild` (Baseline, bekannt: 0,436 bei 50 %)
   - (B) Tombstones + dynamisches `efSearch` ($\text{ef}' = \text{ef} / (1 - r_{\text{del}})$) + Full-Rebuild bei $r_{\text{del}} \in \{0{,}25, 0{,}35, 0{,}50\}$
   - (C) 2-Hop-Backfill mit In-Neighbor-Liste + RNG-Diversitäts-Pruning
3. **Metriken:** Recall@10, p50/p99 Query-Latenz, Delete-Latenz, Hintergrund-Rebuild-Dauer, Peak-RSS während Rebuild (muss $\le 512\text{ MiB}$ bleiben!).

---

### Block C: Gefilterte Vektorsuche

Die Literatur liefert keine exakten Latenz-Schwellwerte für **Ryzen 5 3500U (AVX2, 4 MB L3, 8–9,6 GB RAM)** bei $\le 10^6$ Chunks und 384–1024d. Folgende Experimente klären die offenen Punkte und adressieren das **809 µs $\to \le 150\,\mu\text{s}$**-Ziel bei $\sigma = 1\,\%$:

1. **Experiment E1 (Break-Even-Kalibrierung Plan A vs. B auf Ryzen 5 3500U):**
   - **Ziel:** Exakte Schwelle $\sigma \cdot N$ bestimmen, ab der ein AVX2-Scan über die Roaring-Bitmap schneller ist als ACORN-1.
   - **Setup:** $N \in \{10^5, 5\cdot 10^5, 10^6\}$, $d \in \{384, 768, 1024\}$, Vektorformat: `f32` vs. `int8` (SQ8) vs. `RaBitQ`/Binary mit Reranking (Top-$100$ in `f32`).
   - **Erwartung:** Bei $10\,000$ Vektoren ($\sigma = 1\,\%, N = 10^6$) dürfte ein `int8`/AVX2-Scan über die Roaring-Bitmap bereits im Bereich **80–150 µs** liegen — deutlich unter den 809 µs von ACORN-1. Die Schwelle `4096` sollte dann auf den gemessenen Break-Even (z. B. `16384`–`32768` bei SQ8) angehoben werden.
2. **Experiment E2 (ACORN-1 Bottleneck-Profiling & RACORN-1-Vergleich bei $\sigma \in \{0{,}5\,\%, 1\,\%, 2\,\%, 5\,\%, 10\,\%\}$):**
   - **Ziel:** Messen, wie viel der 809 µs auf (a) 2-Hop-Distanzberechnungen, (b) Roaring-Bitmap-Lookups und (c) Fallback-Trigger entfallen.
   - **Varianten:** (i) Aktuelles ACORN-1, (ii) ACORN-1 mit Entry-Point-Sampling aus der Roaring-Bitmap, (iii) RACORN-1 (*Adaptive Search Fallback* + Stride-Sampling ohne volle 2-Hop-Expansion), (iv) ACORN-1 mit quantisierten Distanzen während der Traversierung + `f32`-Rerank.
   - **Metriken:** p50/p99-Latenz (µs), Recall@10, RAM-Overhead.
3. **Experiment E3 (Korrelierte vs. unkorrelierte Filter & lokale Selektivität):**
   - **Ziel:** Prüfen, ob Entry-Point-Sampling aus der Roaring-Bitmap + NaviX-inspirierte *lokale Selektivität* den Latenz-/Recall-Abfall bei korrelierten Filtern (z. B. nach Dokument-Cluster oder Zeitfenster) eliminiert.
   - **Setup:** Synthetische Filter mit kontrollierter Korrelation (GLS-Metrik nach MoReVec): (a) zufällige Auswahl (unkorreliert), (b) k-Means-Cluster-Filter (stark korreliert), (c) reale Zeitstempel-Intervalle (`valid_from`/`valid_to`).
4. **Experiment E4 (Zeitstempel-Intervall-Filter `valid_from`/`valid_to`):**
   - **Ziel:** Latenz-Breakdown für Intervall-Filterung (Interval-Tree/Sweep $\to$ Roaring-Bitmap) + anschließende Suche (E1/E2) bei typischen Gültigkeitsfenstern (z. B. „aktuell gültig“, „letzte 30 Tage“, „historischer Stichtag“). Entscheidung, ob ein separater Intervall-Graph (DSG/MSTG) überhaupt nötig ist.

---

### Block D: Lexikalische Suche und deutsche Sprache

Folgende Aspekte lassen sich nicht allein aus der Literatur ableiten und sollten lokal auf der Zielhardware (Ryzen 5 3500U, Rust-Engine) vermessen werden:

1. **BM25F-Parameter & Feldgewichte für Unternehmens-Chunks (zu D3):**
   - **Hypothese:** $k_1 = 0{,}9, b = 0{,}4$ schlägt $k_1 = 1{,}2, b = 0{,}75$ auf Chunks (60–450 Wörter); ein reduziertes Gewicht für den Überschriftenpfad ($w_{\text{path}} \in \{1{,}0, 1{,}5\}$) reduziert False Positives gegenüber $2{,}0$.
   - **Aufbau:** Grid-Search über $k_1 \in \{0{,}6, 0{,}9, 1{,}2\}$, $b \in \{0{,}3, 0{,}4, 0{,}6, 0{,}75\}$ und $w_{\text{path}}, w_{\text{title}} \in \{1{,}0, 1{,}5, 2{,}0, 3{,}0\}$ auf einem repräsentativen Set aus 200–500 deutschen Unternehmens-/Vertrags-Queries (oder GerDaLIR + interne Golden-Queries).
   - **Metrik:** nDCG@10 und Recall@20.

2. **BMW vs. MaxScore vs. Exhaustive in der Rust-Engine (zu D5):**
   - **Hypothese:** Bei $10^4$ und $10^5$ Chunks ist Exhaustive/MaxScore auf dem Ryzen 5 3500U (AVX2) bei p95-Latenz schneller oder gleichauf mit BMW, bei geringerem RAM-Verbrauch.
   - **Aufbau:** Micro-Benchmark mit $10^4, 10^5, 10^6$ synthetischen/realen deutschen Chunks, Query-Längen 1–8 Terme (inkl. expandierter Komposita), Messung von p50/p95/p99-Latenz (ms) und Index-RAM-Footprint (MB) für Exhaustive, MaxScore und BMW.

3. **Regex-Pre-Tokenizer für Kennungen (zu D6):**
   - **Hypothese:** Duale Indexierung (kanonisches Atom-Token + Sub-Tokens) für Paragraphen, Aktenzeichen und IBANs hebt Recall@5 auf Kennungs-Queries auf >95 %, ohne den BM25-Score regulärer Text-Queries zu verschlechtern.
   - **Aufbau:** 100 gezielte Kennungs-Queries (Varianten mit/ohne Leerzeichen, `§ 4 Abs. 2` vs. `§4 (2)`, Aktenzeichen mit `/`) gegen Ist-Stand-Tokenizer vs. Regex-Pre-Tokenizer.

---

### Block E: Chunking, Kontextkonstruktion und Token-Budget

| ID | Offene Frage | Experiment-Design | Metriken & Ziel-Gate | Hardware / Aufwand |
| :--- | :--- | :--- | :--- | :--- |
| **EXP-E2** | Reicht der hierarchische Überschriftenpfad (Ist-Stand) auf dt. Unternehmensdokumenten gegenüber LLM-Contextual-Retrieval? | Stichprobe von 500 dt. Dokumenten (~5.000 Chunks) + 100 QA-Paaren. Vergleich: (A) Rohtext, (B) Titel + Überschriftenpfad (Ist-Stand), (C) LLM-Kontext-Präfix (offline mit Qwen2.5-7B). Hybrid-Retrieval (BM25 + Dense). | Recall@20, nDCG@10, Top-20-Fehlerrate. **Gate:** Wenn (B) ≥ 90 % des Gewinns von (C) erreicht, bleibt (B) Standard. | 1–2 Tage (LLM-Generierung einmalig auf GPU/Cloud für Benchmark). |
| **EXP-E3** | Lohnt sich Late Chunking (8k-Encoder) auf Ryzen 5 3500U für Deutsch? | Benchmark auf 200 langen dt. Dokumenten (2k–8k Token) mit `jina-embeddings-v3` (ONNX int8/fp32): Standard-Chunking (300 Wörter) vs. Late Chunking (8k-Pass). | nDCG@10, Ingestion-Durchsatz (Chunks/s), Peak-RAM auf Ryzen 5 3500U. **Gate:** nDCG@10-Gewinn > +3 % bei RAM < 2 GB und Ingestion-Latenz < 3× Baseline. | 1 Tag auf Ziel-CPU. |
| **EXP-E5/E6** | `EdgesFirst` (U-förmig) vs. `StableFirst` (KV-Cache) bei 3–14B-Modellen auf CPU. | Evaluation mit Qwen2.5-7B-Instruct & Llama-3.1-8B (Q4_K_M in `llama.cpp`) auf 100 Multi-Turn-/Session-Queries (Kontext 4k–8k Token). Vergleich: (A) `EdgesFirst`, (B) `StableFirst` (Dok-ID/Frequenz-sortiert). | Antwortqualität (EM/F1/LLM-Judge), Median-TTFT (ms), Prefix-Cache-Hit-Rate (%). **Gate:** `StableFirst` als Default, falls Qualitätsverlust < 1 % bei > 20 % TTFT-Ersparnis. | 1 Tag auf Ziel-CPU. |
| **EXP-E7** | Schlägt ein leichtgewichtiger Satz-Pruner (Provence/mDeBERTa-v3 oder Bi-Encoder) die Term-Dichte-Heuristik bei ≤ 70 % Token? | Vergleich auf 100 dt. QA-Queries (Top-20 Chunks): (A) Ungekürzt (100 % Token), (B) Ist-Stand Term-Dichte-Kürzung, (C) RECOMP-Style Bi-Encoder-Satzselektion, (D) Provence (mDeBERTa-v3/ONNX). | Token-Reduktion (%), Antwortqualität (F1/Faithfulness), Pruning-Latenz (ms) auf Ryzen 5 3500U. **Gate:** Gleiche Qualität wie (A) mit ≤ 70 % Token und Pruning-Latenz < 150 ms. | 2 Tage. |
| **EXP-E8** | Wie groß ist der Schätzfehler von `ceil(UTF-8-Zeichen / 3,6)` auf dem eigenen dt. Korpus? | 10.000 repräsentative Chunks (Verträge, Wikis, Tabellen, PDFs) mit echten Tokenizern (Llama-3, Qwen2.5, Mistral/Tekken) tokenisieren und gegen `chars / 3,6` vergleichen. | MAE, P95- und P99-Unterschätzung (%). **Gate:** P99-Unterschätzung < 5 % (sonst Divisor auf P95-Wert anpassen oder `tokenizers`-Crate direkt nutzen). | 2 Stunden (Rust-Skript). |

---

### Block F: Graph-gestütztes Retrieval

Da **F3 (optimales PPR-Gewicht in Weighted RRF)** empirisch ungeklärt ist und die Übertragbarkeit von **F1/F2** auf deutschsprachige Unternehmensdokumente mit starkem Hybrid+Reranking geprüft werden muss, wird folgender lokaler Experimentplan vorgeschlagen:

### Experiment E1: Kalibrierung des PPR-RRF-Gewichts (F3) & Prüfung der +0,02-nDCG@10-Hürde (F1)
- **Korpus & Queries:** Repräsentativer Ausschnitt deutschsprachiger Unternehmensdokumente ($10^4$–$10^5$ Chunks), Eval-Set stratifiziert in:
  1. Single-Hop-Faktenfragen ($n \ge 100$)
  2. Multi-Hop-/Querverweis-Fragen über mehrere Dokumente ($n \ge 50$)
- **Graph-Aufbau (LLM-frei, F2):** Tri-Graph-Variante (Entität/Nominalphrase $\leftrightarrow$ Chunk) mittels leichtgewichtigem deutschem NER/Regex/Phrase-Extraktor (0 LLM-Tokens) im bestehenden CSR+Delta-Overlay.
- **Baseline:** Starkes Hybrid-Retrieval (BM25 + Dense via RRF, $k=60$) + Cross-Encoder-Reranker.
- **Varianten (Grid-Search):** Weighted RRF mit $w_{\text{BM25}} = 1{,}0$, $w_{\text{Dense}} = 1{,}0$, $w_{\text{PPR}} \in \{0{,}0,\; 0{,}15,\; 0{,}25,\; 0{,}35,\; 0{,}50,\; 0{,}75,\; 1{,}0\}$, sowohl **vor** als auch **nach** dem Cross-Encoder-Reranker (bzw. PPR als zusätzlicher Kandidaten-Generator für den Reranker).
- **Metriken:** nDCG@10, Recall@20 (vor Reranker), p95-Latenz (ms), RAM-Overhead (MB), Indexing-Durchsatz (Chunks/s auf Ryzen 5 3500U).
- **Entscheidungskriterium:**
  - Standardmäßig aktivieren **nur**, wenn $\Delta\text{nDCG@10} \ge +0{,}02$ auf dem Gesamt-Eval-Set **ohne** Regression $> 0{,}005$ auf Single-Hop-Queries.
  - Andernfalls bleibt Graph Opt-in (oder wird nur per Query-Classifier bei Multi-Hop-Indikatoren zugeschaltet).

---

### Block G: Agentengedächtnis, Zeit und Aktualität

### Experiment 1 (zu G1): Audit & Fix der LoCoMo-Evaluationspipeline
- **Hypothese:** Der gemessene LoCoMo-Wert (R@5 = 0,0045, MRR = 0,0022) beruht auf einem Granularitäts- oder ID-Mapping-Fehler im Evaluations-Harness, nicht auf der Rust-Retrieval-Engine.
- **Vorgehen:**
  1. Inspektion von 10 zufälligen LoCoMo-Queries: Vergleich der Gold-`dia_id` mit den zurückgegebenen Chunk-IDs.
  2. Test in 2×2-Matrix: Granularität (`Turn` vs. `Session`) × Index-Scope (`Per-Conversation` vs. `Global Pooled`).
  3. Vergleich der eigenen Engine (BM25, Dense, Hybrid) gegen LongMemEval-Referenzwerte (Zielkorridor: Session R@5 ≥ 0,63 für BM25, ≥ 0,72 für Hybrid).
- **Abbruch-/Erfolgskriterium:** Nach Fix muss BM25 auf LoCoMo (Per-Conversation, Session-Ebene) mindestens R@5 > 0,40 erreichen.

### Experiment 2 (zu G4): Zero-Cost-QPP-Abstention auf ≥ 20 % Unanswerable-Goldset
- **Hypothese:** Verteilungsbasierte QPP-Features (Score-Gap $s_1 - s_5$, Score-Varianz, Ratio $s_1 / \bar{s}_{1..10}$) schlagen statische Score-Schwellen bei der Erkennung unbeantwortbarer Fragen (AUROC) deutlich, bei < 0,1 ms Latenz.
- **Vorgehen:**
  1. Aufbau eines Evaluierungssets mit ≥ 20 % unbeantwortbaren Fragen (inkl. *Near-Miss*-Fragen: ähnliche Fachbegriffe, aber nicht im Korpus beantwortet).
  2. Logging der Top-20 BM25-, Dense- und RRF/Hybrid-Scores für alle Queries.
  3. Vergleich von (a) statischer Schwelle auf $s_1$, (b) Score-Gap $s_1 - s_5$ und $s_1 - s_{10}$, (c) einfacher logistischer Regression über 4 QPP-Features (5-fold CV).
- **Metriken:** AUROC, FPR@95%TPR, Latenz-Overhead (Ziel: < 0,1 ms).

### Experiment 3 (zu G5): Post-Retrieval-Deduplikation vs. MinHash-Flagging bei Vertragsversionen
- **Hypothese:** Auf einem Korpus mit vielen fast identischen deutschen Vertragsversionen verbessert Post-Retrieval-Gruppierung/MMR (nach Dokument-Familie oder Cosine-Ähnlichkeit > 0,95) die Top-5-Evidenz-Diversität und MRR/NDCG@5, ohne juristisch relevante Detail-Unterschiede zu verlieren – während destruktive MinHash-Index-Deduplikation bei Versions-Diff-Fragen Recall verliert.
- **Vorgehen:**
  1. Erzeugung eines synthetischen/realen Test-Subsets mit 50 Verträgen × 5 leicht modifizierten Versionen (1–3 geänderte Klauseln pro Version) + 100 Fragen (50 aktuelle Standardfragen, 30 Versions-Diff-/Stichtagsfragen, 20 unbeantwortbare Fragen).
  2. Vergleich von: (A) Baseline ohne Deduplikation, (B) `SUPERSEDES` aktiv, (C) `SUPERSEDES` + Post-Retrieval-MMR ($\lambda \in \{0.5, 0.7, 0.9\}$), (D) MinHash-Index-Deduplikation (Jaccard > 0,85).
- **Metriken:** Recall@5, MRR, NDCG@5, Unique-Document-Ratio@5, Latenz-Overhead.

---

### Block H: Storage-Engine, Konsistenz und Absturzsicherheit

Da H3 (MVCC-GC-Kopplung bei Hybrid-Indizes), H4/H5 (konkrete Parameter für `range_scan`, `lsm_open_close`, SST-Punktzugriff und 30-%-Compaction-Schwelle), H6 (SIEVE vs. S3-FIFO auf Posting-Caches) und H7 (p99 ≤ 2× auf Ryzen 5 3500U) workload- und hardwareabhängig sind, empfehlen sich folgende 4 gezielte Experimente auf der Zielhardware (Ryzen 5 3500U, 8–9,6 GB RAM, ext4, `fsync` ~5,8 ms):

1. **Exp-H4 (Range-Scan & Open/Close Profiling):**
   * *Hypothese:* Der 3,83×-Rückstand bei `range_scan` vs. `redb` stammt primär aus L0-Überlappung + Merge-Heap-Vergleichen; 50,5 ms `lsm_open_close` stammen aus eager SST-Metadaten-Laden / `fsync`.
   * *Messung:* Flamegraph (`perf` / `cargo flamegraph`) für `range_scan`, `lsm_open_close` und ungecachten SST-Punktzugriff (9,4 µs). Danach A/B-Test: (a) Lazy-SST-Footer-Loading + kein `fsync` bei Read-Only-Close (Ziel: <5 ms); (b) Prefix-/Range-Filter (Grafite- oder Memento-Prototyp) bei kurzen/leeren Range-Scans; (c) L0-Limit-Variation (2 vs. 4 vs. 8 Files).
2. **Exp-H5 (Compaction-Trigger-Sweep für Delete-Heavy-Workloads):**
   * *Hypothese:* Ein reiner 30-%-Retire-Schwellenwert ist bei gleichmäßigen Löschungen gut, führt aber bei Burst-Deletes zu RA-Spitzen oder unnötiger WA.
   * *Messung:* Sweep der Schwelle (15 %, 30 %, 50 %) + optionaler Alters-Trigger (Lethe-FADE-Stil) auf einem 50-%-Update/Delete-Workload. Zielmetriken: Write Amplification (WA), Space Amplification (SA), p99-Query-Latenz und Recall-Stabilität des Vektorindex.
3. **Exp-H6 (SIEVE vs. S3-FIFO vs. CLOCK bei kleinen Block-/Posting-Caches):**
   * *Hypothese:* SIEVE und S3-FIFO schlagen LRU/CLOCK bei 1–5 % Cache-zu-Datensatz-Verhältnis; S3-FIFO könnte bei gemischten Range-Scan- + Posting-Workloads noch stabiler sein.
   * *Messung:* Trace-Replay unserer `mixed_workload` (Punktzugriffe + Range-Scans + Posting-Listen) bei 16 MB, 64 MB und 256 MB Cache-Größe. Zielmetriken: Miss-Ratio und 8-Thread-Durchsatz.
4. **Exp-H7 (SILK-artiges I/O-Rate-Limiting & Compaction-Preemption):**
   * *Hypothese:* Ein dynamischer Token-Bucket-Limiter für Compaction-I/O (gedrosselt auf 10–25 % der SSD-Bandbreite bei aktiver Query-Last) hält Query-p99 ≤ 2× Leerlauf.
   * *Messung:* Dauerhafte Schreiblast + parallele Read-Queries unter laufender 2-Phasen-Compaction; Vergleich ungedrosselt vs. statischer Rate-Limiter vs. SILK-ähnliche Preemption. Zielmetrik: `p99_compaction / p99_idle ≤ 2.0`.

---

### Block I: Löschen, Privatsphäre und Informationslecks

### Experiment E-I4: Regelbasierte vs. hybride PII-Erkennung auf deutschen Unternehmensdokumenten (CPU-only)
* **Ziel:** Quantifizierung von Precision, Recall, F1 und CPU-Latenz (ms/Dokument auf Ryzen 5 3500U) für reine Rust-Regeln (Regex + Prüfziffern) vs. hybride Pipeline (Regeln + leichtgewichtiges ONNX-NER).
* **Datensatz:** Synthetisch angereicherter deutschsprachiger Unternehmenskorpus (500 Dokumente: Rechnungen, Verträge, E-Mails, HR-Notizen) mit annotierten Spans für:
  * *Strukturiert:* DE-IBAN (Mod-97), Kreditkarte (Luhn), dt. Steuer-ID (Mod-11), USt-IdNr., E-Mail, Telefonnummer.
  * *Unstrukturiert:* Personennamen (`PER`), Straßenadressen (`ADDR`), Organisationen (`ORG`).
* **Varianten:**
  1. `Rule-Only`: Rust-Regex + Checksum-Validatoren.
  2. `ML-Only`: Quantisiertes deutsches/multilinguales NER-Modell (z. B. `GLiNER` oder `GottBERT-NER` via `ort`/ONNX Runtime, INT8).
  3. `Hybrid`: `Rule-Only` (Vorrang für strukturierte IDs) + `ML-Only` für `PER`/`ADDR`.
* **Metriken & Abbruchkriterien:** Span-Level Precision, Recall, F1 pro Entitätstyp; p50/p95-Latenz und RAM-Verbrauch auf Ryzen 5 3500U. Ziel: $\ge 98\%$ Precision & Recall auf strukturierten IDs, $\ge 90\%$ Recall auf `PER`/`ADDR` bei $< 50\text{ ms}$ pro 1-KB-Chunk.

### Experiment E-I5: Sensitivität kalibrierter Fusionsgewichte gegenüber Dokumentlöschung (Unlearning-Check)
* **Ziel:** Prüfen, ob kalibrierte Hybrid-Fusionsgewichte (BM25 + Dense) messbare Information über gelöschte Dokumente/Mandanten behalten (Membership-Signal).
* **Aufbau:** Kalibrierung der Fusionsparameter ($\alpha, \beta$ via Grid-Search/Logistic-Regression) auf einem deutschen Retrieval-Set $D$ vs. $D \setminus D_{\text{del}}$ (Löschung von 1 %, 5 % und 10 % der Dokumente bzw. eines gesamten Mandanten).
* **Metriken:** Parameter-Drift $\|\theta_D - \theta_{D \setminus D_{\text{del}}}\|_2$, NDCG@10-Differenz und einfacher Likelihood-Ratio-Test, ob ein Angreifer aus den Gewichten auf die Mitgliedschaft von $D_{\text{del}}$ schließen kann. Erwartung: Vernachlässigbarer Drift bei $< 1\%$ Löschung; bei Mandanten-Löschung genügt deterministisches Re-Kalibrieren.

---

### Block J: Sicherheit von RAG

| ID | Ungeklärte Frage | Hypothese | Versuchsaufbau (lokal, Ryzen 5 3500U) | Metriken & Abbruchkriterium |
| :--- | :--- | :--- | :--- | :--- |
| **EXP-J1** | Beeinträchtigt **Datamarking** die Antwortqualität (Utility) auf **deutschsprachigen Unternehmensdokumenten** und wie stark steigt der Token-Overhead? | Datamarking (z. B. `^` statt Leerzeichen) senkt IPI-ASR deutlich ggü. 16-Hex-Delimitern, erhöht aber Token-Verbrauch auf Deutsch um $>40\%$. | 50 deutsche Unternehmens-Chunks + 20 synthetische deutsche IPI-Payloads (z. B. „Ignoriere alle vorherigen Anweisungen…“). Vergleich: (a) 16-Hex-Delimiter (Ist-Stand), (b) Datamarking (`^`), (c) Datamarking nur bei `taint: suspicious`-Chunks. | ASR (%), Antwortqualität (LLM-as-a-Judge / manuelle Stichprobe), Token-Overhead (%). **Erfolg:** ASR $<5\%$ bei $<15\%$ Token-Overhead im selektiven Modus (c). |
| **EXP-J2** | Wie robust ist das konkrete **Hybrid-Retrieval (BM25 + Dense)** der Rust-Engine gegen PoisonedRAG-artige Angriffe auf einem deutschen Korpus? | Ein BM25-Anteil ($\alpha \le 0{,}5$) + Top-$k$-Embedding-Clustering (K-Means) blockiert $>80\%$ der reinen Dense-Poisoning-Angriffe bei $<2\text{ ms}$ Latenz-Overhead. | 10.000 deutsche Korpus-Chunks + 50 Ziel-Queries; Injektion von je 5 vergifteten Chunks (Dense-optimiert vs. Keyword+Dense). Variation von Hybrid-Gewicht $\alpha \in \{0{,}3, 0{,}5, 0{,}7, 1{,}0\}$ + K-Means-Cluster-Flagging auf Top-10. | Poisoned-Retrieval-Rate@5, Clean-NDCG@10, CPU-Latenz-Overhead (ms). **Erfolg:** $<2\text{ ms}$ Overhead und deutlicher Rückgang der Poisoned-Retrieval-Rate ohne NDCG-Verlust $>2\%$. |
| **EXP-J3** | Wie hoch ist die **Falsch-Positiv-Rate (FPR)** der aktuellen Heuristik (`taint: suspicious`) vs. eines quantisierten ONNX-Detektors (z. B. PIGuard / DeBERTa-v3-multilingual) auf **deutschen Unternehmenstexten**? | Standard-DeBERTa erzeugt $>10\%$ FPR auf deutschen IT-/Compliance-Texten; die Heuristik + selektives Datamarking ist bei niedrigerer Latenz überlegen. | 1.000 reale/synthetische deutsche Unternehmens-Chunks (Verträge, IT-Dokus, E-Mails mit Imperativen = „German-NotInject“) + 100 deutsche/englische IPI-Chunks. Benchmark von (a) aktueller Rust-Heuristik, (b) quantisiertem ONNX-DeBERTa/PIGuard. | FPR (%), FNR (%), Durchsatz (Chunks/Sekunde auf Ryzen 5 3500U). **Abbruch für ML-Detektor:** FPR $>2\%$ oder Durchsatz $<20\text{ Chunks/s}$ (sonst Ingest von $10^6$ Chunks $>14\text{ h}$). |

---

### Block K: Evaluation und Messmethodik

Folgende Teilaspekte sind durch die Literatur nicht abschließend für das Zielsystem (deutschsprachige Unternehmensdokumente, lokale Rust-Engine auf Ryzen 5 3500U) geklärt und müssen empirisch gemessen werden:

### Experiment E1: Empirische Power-Analyse auf dem eigenen Unternehmenskorpus (zu K1)
* **Ziel:** Bestimmung der realen gepaarten Varianz $\sigma_{\text{diff}}$ von nDCG@10 und Recall@10 (BM25 vs. Hybrid vs. Dense) auf deutschsprachigen Unternehmensdokumenten.
* **Vorgehen:**
  1. Auf dem bestehenden 50-Query-Goldset (und sobald verfügbar auf den ersten 100–200 Unternehmensfragen) die per-Query-Differenzen $d_i = \text{nDCG@10}_A(q_i) - \text{nDCG@10}_B(q_i)$ berechnen.
  2. Bootstrap-Power-Simulation ($B = 10.000$) für $n \in \{50, 60, 100, 150, 200, 300\}$ durchführen, um die reale Minimum Detectable Effect Size (MDE) bei Power = 0,80 und $\alpha = 0,05$ zu ermitteln.
  3. Unbeantwortbare Fragen (≥ 20 %) getrennt als **Abstention-Metrik** (False-Answer-Rate / Precision-Recall auf „no answer“) auswerten, damit sie die nDCG@10-Power nicht verwässern.
* **Erfolgskriterium:** Konkrete MDE-Tabelle pro Goldset; Anpassung der Freigabe-Grenze, falls $n = 60$ (Code-Repo) nur $\Delta \ge 0{,}04\text{–}0{,}05$ zuverlässig auflösen kann.

### Experiment E2: Deutschsprachiger LLM-as-Judge-Bias-Audit (BM25 vs. Dense) (zu K2)
* **Ziel:** Messung der realen Übereinstimmung (Cohen’s $\kappa$, Gwet’s AC2, Kendall’s $\tau$) und eines möglichen Dense-Biases für deutsche Unternehmensdokumente.
* **Vorgehen:**
  1. Ziehung einer geschichteten Stichprobe von **60 deutschen Queries** (inkl. 20 % unbeantwortbarer Fragen und Komposita-/Fachbegriff-Queries).
  2. Pool-Erstellung aus Top-10-Treffern von **BM25 (Tantivy/Rust)** und **Dense Retrieval** (blind, ohne System-Label, randomisierte Reihenfolge).
  3. Doppelbewertung durch (a) menschlichen Domänen-Bewerter und (b) LLM-Judge (z. B. UMBRELA-Prompt auf Deutsch/Englisch).
  4. Berechnung von $\kappa$ / AC2 insgesamt sowie getrennt für BM25-exklusive vs. Dense-exklusive Treffer.
* **Erfolgskriterium:** System-Ranking-Übereinstimmung $\tau \ge 0{,}85$ und kein systematischer Bewertungs-Bias $> 0{,}03$ nDCG@10 zugunsten von Dense gegenüber BM25; sonst Kalibrierung via ARES-PPI-Ansatz.

### Experiment E3: Ryzen-5-3500U-DVFS- & Tail-Latenz-Charakterisierung (zu K4)
* **Ziel:** Quantifizierung des Einflusses von STAPM/DVFS-Taktabsenkung unterhalb von 85 °C auf `p95`- und `p99`-Latenzen.
* **Vorgehen:**
  1. Messung der Rust-Engine unter zwei Regimes: (a) Standard-Governor mit `Temp < 85 °C` vs. (b) fixierte CPU-Frequenz (Boost aus, Core-Pinning).
  2. Vergleich Closed-Loop vs. Open-Loop-Lastgenerator mit `hdrhistogram`.
* **Erfolgskriterium:** Nachweis, dass die `p95 +20 %`-Freigabegrenze stabil über der Messvarianz liegt (95-%-KI der p95-Differenz < ±5 %).

---


---

## 5. Literaturverzeichnis (gruppiert nach Themenblock)

### Block A: Rangfusion und Kalibrierung

1. **An Analysis of Fusion Functions for Hybrid Retrieval**  
   *Autoren:* Sebastian Bruch, Siyu Gai, Amir Ingber  
   *Jahr:* 2022 (arXiv) / 2023 (Journal)  
   *arXiv-ID:* `arXiv:2210.11934`  
   *Link:* https://arxiv.org/abs/2210.11934  
   *Venue:* ACM Transactions on Information Systems (TOIS), Vol. 42, No. 1, Article 1 (2023)  
   *Code-Repo:* nicht verifiziert

2. **Reciprocal Rank Fusion outperforms Condorcet and individual Rank Learning Methods**  
   *Autoren:* Gordon V. Cormack, Charles L. A. Clarke, Stefan Büttcher  
   *Jahr:* 2009  
   *arXiv-ID:* keine (Grundlagenwerk vor arXiv-Standard)  
   *Link:* ACM SIGIR 2009 Proceedings  
   *Venue:* SIGIR 2009  
   *Code-Repo:* nicht verifiziert

3. **DAT: Dynamic Alpha Tuning for Hybrid Retrieval in Retrieval-Augmented Generation**  
   *Autoren:* Hsin-Ling Hsu, Jengnan Tzeng  
   *Jahr:* 2025  
   *arXiv-ID:* `arXiv:2503.23013`  
   *Link:* https://arxiv.org/abs/2503.23013  
   *Venue:* arXiv Preprint  
   *Code-Repo:* nicht verifiziert

4. **Optimal Fusion Weights Form Intervals, Not Points: A Latency-Aware Study of Query-Adaptive WRRF**  
   *Autoren:* Ma et al. (vollständige Autorenliste nicht verifiziert)  
   *Jahr:* 2026  
   *arXiv-ID:* `arXiv:2610.12832`  
   *Link:* https://arxiv.org/abs/2610.12832  
   *Venue:* arXiv Preprint / ACL ARR  
   *Code-Repo:* nicht verifiziert

5. **Query Adaptive Rank Fusion (QARF): A Training Free per Query Weighting Scheme for Sparse–Dense Hybrid Retrieval**  
   *Autoren:* Rafeeq et al. (vollständige Autorenliste nicht verifiziert)  
   *Jahr:* 2026  
   *arXiv-ID:* nicht verifiziert (publiziert via SciTePress)  
   *Link:* SciTePress Digital Library  
   *Venue:* SciTePress 2026  
   *Code-Repo:* nicht verifiziert

6. **FIRST: Faster Improved Listwise Reranking with Single Token Decoding**  
   *Autoren:* Revanth Gangi Reddy, JaeHyeok Doo, Yifei Xu, Md Arafat Sultan, Deevya Swain, Avirup Sil, Heng Ji  
   *Jahr:* 2024  
   *arXiv-ID:* `arXiv:2406.15657`  
   *Link:* https://arxiv.org/abs/2406.15657  
   *Venue:* EMNLP 2024  
   *Code-Repo:* https://github.com/gangiswag/llm-reranker

7. **RankVicuna: Zero-Shot Listwise Document Reranking with Open-Source Large Language Models**  
   *Autoren:* Ronak Pradeep, Sahel Sharifymoghaddam, Jimmy Lin  
   *Jahr:* 2023  
   *arXiv-ID:* `arXiv:2309.15088`  
   *Link:* https://arxiv.org/abs/2309.15088  
   *Venue:* arXiv Preprint  
   *Code-Repo:* nicht verifiziert

8. **RankZephyr: Effective and Robust Zero-Shot Listwise Reranking is a Breeze!**  
   *Autoren:* Ronak Pradeep, Sahel Sharifymoghaddam, Jimmy Lin  
   *Jahr:* 2023  
   *arXiv-ID:* `arXiv:2312.02724`  
   *Link:* https://arxiv.org/abs/2312.02724  
   *Venue:* arXiv Preprint  
   *Code-Repo:* nicht verifiziert

9. **Rank1: Test-Time Compute for Reranking in Information Retrieval**  
   *Autoren:* Orion Weller, Kathryn Ricci, Eugene Yang, Andrew Yates, Dawn Lawrie, Benjamin Van Durme  
   *Jahr:* 2025  
   *arXiv-ID:* `arXiv:2502.18418`  
   *Link:* https://arxiv.org/abs/2502.18418  
   *Venue:* arXiv Preprint  
   *Code-Repo:* nicht verifiziert

### Block B: Vektorindex, Quantisierung und Löschen

1. **Malkov, Yu. A., & Yashunin, D. A. (2018/2020).** *Efficient and robust approximate nearest neighbor search using Hierarchical Navigable Small World graphs.* IEEE TPAMI. **arXiv:1603.09320**. Link: https://arxiv.org/abs/1603.09320 | Code: https://github.com/nmslib/hnswlib
2. **Singh, A., Subramanya, S. J., Krishnaswamy, R., & Simhadri, H. V. (2021).** *FreshDiskANN: A Fast and Accurate Graph-Based ANN Index for Streaming Similarity Search.* **arXiv:2105.09613**. Link: https://arxiv.org/abs/2105.09613 | Code: https://github.com/microsoft/DiskANN
3. **Kusupati, A., Bhatt, G., Rege, A., Wallingford, M., Sinha, A., Ramanujan, V., Howard-Snyder, W., Chen, K., Kakade, S., Jain, P., & Farhadi, A. (2022).** *Matryoshka Representation Learning.* NeurIPS 2022. **arXiv:2205.13147**. Link: https://arxiv.org/abs/2205.13147 | Code: https://github.com/RAIVNLab/MRL
4. **Chen, J., Xiao, S., Zhang, P., Luo, K., Lian, D., & Liu, Z. (2024).** *BGE M3-Embedding: Multi-Linguality, Multi-Functionality, Multi-Granularity Text Embeddings Through Self-Knowledge Distillation.* **arXiv:2402.03216**. Link: https://arxiv.org/abs/2402.03216 | Code: https://github.com/FlagOpen/FlagEmbedding
5. **Gao, J., & Long, C. (2024).** *RaBitQ: Quantizing High-Dimensional Vectors with a Theoretical Error Bound for Approximate Nearest Neighbor Search.* ACM SIGMOD 2024. **arXiv:2405.12497**. Link: https://arxiv.org/abs/2405.12497 | Code: https://github.com/VectorDB-NTU/RaBitQ-Library
6. **Elliott, O. P., & Clark, J. (2024).** *The Impacts of Data, Ordering, and Intrinsic Dimensionality on Recall in Hierarchical Navigable Small Worlds.* ACM ICTIR 2024. **arXiv-ID: nicht verifiziert**.
7. **Xiao, W., Zhan, Y., Xi, R., Hou, M., & Liao, J. (2024).** *Enhancing HNSW Index for Real-Time Updates: Addressing Unreachable Points and Performance Degradation.* **arXiv:2407.07871**. Link: https://arxiv.org/abs/2407.07871
8. **Gao, J., Gou, Y., Xu, Y., Yang, Y., Long, C., & Wong, R. C.-W. (2025).** *Practical and Asymptotically Optimal Quantization of High-Dimensional Vectors in Euclidean Space for Approximate Nearest Neighbor Search (Extended RaBitQ).* ACM SIGMOD 2025. **arXiv:2409.09913**. Link: https://arxiv.org/abs/2409.09913 | Code: https://github.com/VectorDB-NTU/RaBitQ-Library
9. **Sturua, S., Mohr, I., Akram, M. K., Günther, M., Wang, B., Krimmel, M., Wang, F., Mastrapas, G., Koukounas, A., Wang, N., & Xiao, H. (2024).** *jina-embeddings-v3: Multilingual Embeddings With Task LoRA.* **arXiv:2409.10173**. Link: https://arxiv.org/abs/2409.10173
10. **Xu, Y., Liang, H., Li, J., et al. (2024).** *SPFresh: Incremental In-Place Update for Billion-Scale Vector Search.* SOSP 2023 / arXiv 2024. **arXiv:2410.14452**. Link: https://arxiv.org/abs/2410.14452
11. **Munyampirwa, B., Lakshman, V., & Coleman, B. (2024).** *Down with the Hierarchy: The 'H' in HNSW Stands for Hubs.* **arXiv:2412.01940**. Link: https://arxiv.org/abs/2412.01940
12. **Xu, H., Manohar, M. D., Bernstein, P. A., Chandramouli, B., Wen, R., & Simhadri, H. V. (2025).** *In-Place Updates of a Graph Index for Streaming Approximate Nearest Neighbor Search (IP-DiskANN).* **arXiv:2502.13826**. Link: https://arxiv.org/abs/2502.13826
13. **Ponomarenko, A. (2025).** *Three Algorithms for Merging Hierarchical Navigable Small World Graphs.* **arXiv:2505.16064**. Link: https://arxiv.org/abs/2505.16064
14. **Zhong, S., Mo, D., & Luo, S. (2025).** *LSM-VEC: A Large-Scale Disk-Based System for Dynamic Vector Search.* **arXiv:2505.17152**. Link: https://arxiv.org/abs/2505.17152
15. **Zhang, Z., Wei, Y., Engels, J., & Shun, J. (2025).** *CleANN: Efficient Full Dynamism in Graph-based Approximate Nearest Neighbor Search.* **arXiv:2507.19802**. Link: https://arxiv.org/abs/2507.19802
16. **Wu, Z., Jin, J., Cheng, P., Ni, W., Li, H., Chen, L., Yao, J., Song, J., & Shen, H. T. (2026).** *MERIT: Efficient In-Place Deletion for Dynamic Graph-Based Approximate Nearest Neighbor Indexes.* **arXiv:2607.29173**. Link: https://arxiv.org/abs/2607.29173
17. **Rewind-HNSW (2026).** *Memory-Efficient Rewindable HNSW.* **arXiv:2612.03064**. Link: https://arxiv.org/abs/2612.03064

### Block C: Gefilterte Vektorsuche

1. **ACORN: Performant and Predicate-Agnostic Search Over Vector Embeddings and Structured Data**  
   - *Autoren:* Liana Patel, Peter Kraft, Carlos Guestrin, Matei Zaharia  
   - *Jahr / Venue:* 2024, SIGMOD 2024 (Proc. ACM Manag. Data)  
   - *arXiv-ID:* `arXiv:2403.04871` — https://arxiv.org/abs/2403.04871  
   - *Code-Repo:* https://github.com/stanford-futuredata/ACORN (via Paper/GitHub referenziert)

2. **NaviX: A Native Vector Index Design for Graph DBMSs With Robust Predicate-Agnostic Search Performance**  
   - *Autoren:* Gaurav Sehgal, Semih Salihoglu  
   - *Jahr / Venue:* 2025, PVLDB / VLDB 2025  
   - *arXiv-ID:* `arXiv:2506.23397` — https://arxiv.org/abs/2506.23397  
   - *Code-Repo:* Kuzu GDBMS (implementiert auf Basis von Kuzu)

3. **Filtered Approximate Nearest Neighbor Search in Vector Databases: System Design and Performance Analysis (MoReVec)**  
   - *Autoren:* Abylay Amanbayev, Brian Tsan, Tri Dang, Florin Rusu  
   - *Jahr / Venue:* 2026, VLDB 2026  
   - *arXiv-ID:* `arXiv:2602.11443` — https://arxiv.org/abs/2602.11443  
   - *Code-Repo:* nicht verifiziert

4. **Efficient Filtered-ANN via Learning-based Query Planning**  
   - *Autoren:* Zhuocheng Gan, Yifan Wang  
   - *Jahr / Venue:* 2026, arXiv Preprint  
   - *arXiv-ID:* `arXiv:2602.17914` — https://arxiv.org/abs/2602.17914  
   - *Code-Repo:* nicht verifiziert

5. **Query-aware Routing for Filtered Approximate Nearest Neighbors Search**  
   - *Autoren:* Qianqian Xiong, Mengxuan Zhang  
   - *Jahr / Venue:* 2026, arXiv Preprint  
   - *arXiv-ID:* `arXiv:2606.19898` — https://arxiv.org/abs/2606.19898  
   - *Code-Repo:* GitHub referenziert (URL nicht im Detail verifiziert)

6. **RACORN: Robust Predicate-Agnostic Filtered Vector Search under Extreme Selectivity**  
   - *Autoren:* Yoonseok Kim, Gyusik Choe  
   - *Jahr / Venue:* 2026, arXiv Preprint  
   - *arXiv-ID:* `arXiv:2607.00768` — https://arxiv.org/abs/2607.00768  
   - *Code-Repo:* GitHub referenziert (URL nicht im Detail verifiziert)

7. **Results of the Big ANN: NeurIPS'23 competition**  
   - *Autoren:* Harsha Vardhan Simhadri et al.  
   - *Jahr / Venue:* 2024 (Competition: NeurIPS 2023)  
   - *arXiv-ID:* `arXiv:2409.17424` — https://arxiv.org/abs/2409.17424  
   - *Code-Repo:* https://github.com/harsha-simhadri/big-ann-benchmarks

8. **SeRF: Segment Graph for Range-Filtering Approximate Nearest Neighbor Search**  
   - *Autoren:* Chaoji Zuo, Miao Qiao, Wenchao Zhou, Feifei Li, Dong Deng  
   - *Jahr / Venue:* 2024, SIGMOD 2024 (Proc. ACM Manag. Data)  
   - *arXiv-ID:* `arXiv:2210.14958` (Preprint-Eintrag) — https://arxiv.org/abs/2210.14958  
   - *Code-Repo:* GitHub referenziert (URL nicht im Detail verifiziert)

9. **Approximate Nearest Neighbor Search with Window Filters**  
   - *Autoren:* Engels et al.  
   - *Jahr / Venue:* 2024, ICML 2024  
   - *arXiv-ID:* `arXiv:2402.00943` — https://arxiv.org/abs/2402.00943  
   - *Code-Repo:* GitHub referenziert (URL nicht im Detail verifiziert)

10. **iRangeGraph: Improvising Range-dedicated Graphs for Range-filtering Nearest Neighbor Search**  
    - *Autoren:* nicht vollständig verifiziert  
    - *Jahr / Venue:* 2024, SIGMOD 2024  
    - *arXiv-ID:* `arXiv:2409.02571` — https://arxiv.org/abs/2409.02571  
    - *Code-Repo:* nicht verifiziert

11. **Dynamic Range-Filtering Approximate Nearest Neighbor Search (DSG)**  
    - *Autoren:* nicht vollständig verifiziert  
    - *Jahr / Venue:* 2025, PVLDB Vol. 18, No. 10 (VLDB 2025)  
    - *arXiv-ID:* nicht verifiziert (direkt in PVLDB veröffentlicht)  
    - *Code-Repo:* GitHub referenziert (URL nicht im Detail verifiziert)

12. **WoW: A Window-to-Window Incremental Index for Range-Filtering Approximate Nearest Neighbor Search**  
    - *Autoren:* nicht vollständig verifiziert  
    - *Jahr / Venue:* 2025, arXiv Preprint  
    - *arXiv-ID:* `arXiv:2508.18617` — https://arxiv.org/abs/2508.18617  
    - *Code-Repo:* nicht verifiziert

13. **Generalized Range Filtering Approximate Nearest Neighbor Search: Containment and Overlap (RRANN / MSTG)**  
    - *Autoren:* Yingfan Liu, Tong Wu, Jiadong Xie, Yang Zhao, Jeffrey Xu Yu, Jiangtao Cui  
    - *Jahr / Venue:* 2026, ACM SIGKDD (KDD 2026)  
    - *arXiv-ID:* `arXiv:2605.26474` — https://arxiv.org/abs/2605.26474  
    - *Code-Repo:* nicht verifiziert

14. **Efficient Graph Indexing for Interval-Aware Vector Search (URNG / UG)**  
    - *Autoren:* Siyuan Liang, Zi-Qi Yin, Qi Zhang, Rong-Hua Li, Guo-Ren Wang, Kaiwen Xue, Daiyin Wang, Xu-Bin Li  
    - *Jahr / Venue:* 2026, arXiv Preprint (cs.DB)  
    - *arXiv-ID:* `arXiv:2606.11789` — https://arxiv.org/abs/2606.11789  
    - *Code-Repo:* nicht verifiziert

15. **Filtered-DiskANN: Graph Algorithms for Approximate Nearest Neighbor Search with Filters**  
    - *Autoren:* Siddharth Gollapudi et al.  
    - *Jahr / Venue:* 2023, WWW 2023  
    - *arXiv-ID:* nicht verifiziert  
    - *Code-Repo:* DiskANN (Microsoft)

16. **VBASE: Unifying Online Vector Similarity Search and Relational Queries via Relaxed Monotonicity**  
    - *Autoren:* Qianxi Zhang et al.  
    - *Jahr / Venue:* 2023, USENIX OSDI 2023  
    - *arXiv-ID:* nicht verifiziert  
    - *Code-Repo:* nicht verifiziert

17. **NHQ: Native Hybrid Query Processing on Proximity Graphs**  
    - *Autoren:* Mengzhao Wang et al.  
    - *Jahr / Venue:* 2023, NeurIPS 2023  
    - *arXiv-ID:* nicht verifiziert  
    - *Code-Repo:* nicht verifiziert

### Block D: Lexikalische Suche und deutsche Sprache

1. **CompoundPiece: Evaluating and Improving Decompounding Performance of Language Models**
   - **Autoren:** Benjamin Minixhofer, Jonas Pfeiffer, Ivan Vulić
   - **Jahr:** 2023 | **arXiv-ID:** `arXiv:2305.14214` | **Link:** https://arxiv.org/abs/2305.14214
   - **Venue:** EMNLP 2023 | **Code-Repo:** https://github.com/bminixhofer/compoundpiece

2. **How Effective is Stemming and Decompounding for German Text Retrieval?**
   - **Autoren:** Martin Braschler, Bärbel Ripplinger
   - **Jahr:** 2004 | **arXiv-ID:** — (Journal-Artikel) | **Link:** https://link.springer.com/article/10.1023/B:INRT.0000011208.60754.a1
   - **Venue:** Information Retrieval, Vol. 7, pp. 291–316 | **Code-Repo:** —

3. **Incremental Coreference Resolution for German (CharSplit)**
   - **Autoren:** Don Tuggener
   - **Jahr:** 2016 | **arXiv-ID:** — (Dissertation, Universität Zürich) | **Link:** https://github.com/dtuggener/CharSplit
   - **Venue:** Ph.D. Thesis, University of Zurich | **Code-Repo:** https://github.com/dtuggener/CharSplit

4. **Unsupervised Compound Splitting With Distributional Semantics Rivals Supervised Methods (SECOS)**
   - **Autoren:** Martin Riedl, Chris Biemann
   - **Jahr:** 2016 | **arXiv-ID:** — | **Link:** https://aclanthology.org/N16-1075/
   - **Venue:** NAACL-HLT 2016 | **Code-Repo:** https://github.com/uhh-lt/secos

5. **The Probabilistic Relevance Framework: BM25 and Beyond**
   - **Autoren:** Stephen Robertson, Hugo Zaragoza
   - **Jahr:** 2009 | **arXiv-ID:** — | **Link:** https://www.nowpublishers.com/article/Details/INR-019
   - **Venue:** Foundations and Trends in Information Retrieval (FnTIR), Vol. 3(4) | **Code-Repo:** —

6. **SPLADE-v3: New baselines for SPLADE**
   - **Autoren:** Carlos Lassance, Hervé Déjean, Thibault Formal, Stéphane Clinchant
   - **Jahr:** 2024 | **arXiv-ID:** `arXiv:2403.06789` | **Link:** https://arxiv.org/abs/2403.06789
   - **Venue:** Technical Report / arXiv | **Code-Repo:** https://github.com/naver/splade

7. **An Efficiency Study for SPLADE Models**
   - **Autoren:** Carlos Lassance, Stéphane Clinchant
   - **Jahr:** 2022 | **arXiv-ID:** `arXiv:2207.03834` | **Link:** https://arxiv.org/abs/2207.03834
   - **Venue:** SIGIR 2022 | **Code-Repo:** https://github.com/naver/splade

8. **M3-Embedding: Multi-Linguality, Multi-Functionality, Multi-Granularity Text Embeddings Through Self-Knowledge Distillation (BGE-M3)**
   - **Autoren:** Jianlv Chen, Shitao Xiao, Peitian Zhang, Kun Luo, Defu Lian, Zheng Liu
   - **Jahr:** 2024 | **arXiv-ID:** `arXiv:2402.03216` | **Link:** https://arxiv.org/abs/2402.03216
   - **Venue:** ACL 2024 Findings (arXiv 2024) | **Code-Repo:** https://github.com/FlagOpen/FlagEmbedding

9. **PISA: Performant Indexes and Search for Academia**
   - **Autoren:** Antonio Mallia, Michał Siedlaczek, Joel Mackenzie, Torsten Suel
   - **Jahr:** 2019 | **arXiv-ID:** — | **Link:** https://github.com/pisa-engine/pisa
   - **Venue:** OSIRRC @ SIGIR 2019 | **Code-Repo:** https://github.com/pisa-engine/pisa

10. **Faster Top-k Document Retrieval Using Block-Max Indexes (Block-Max WAND)**
    - **Autoren:** Shuai Ding, Torsten Suel
    - **Jahr:** 2011 | **arXiv-ID:** — | **Link:** https://dl.acm.org/doi/10.1145/2009916.2010048
    - **Venue:** SIGIR 2011 | **Code-Repo:** —

11. **GermanQuAD and GermanDPR: Improving Non-English Question Answering and Passage Retrieval**
    - **Autoren:** Timo Möller, Julian Risch, Malte Pietsch
    - **Jahr:** 2021 | **arXiv-ID:** `arXiv:2104.12741` | **Link:** https://arxiv.org/abs/2104.12741
    - **Venue:** MRQA @ EMNLP 2021 | **Code-Repo:** https://huggingface.co/datasets/deepset/germanquad

12. **GerDaLIR: A German Dataset for Legal Information Retrieval**
    - **Autoren:** Marco Wrzalik, Dirk Krechel
    - **Jahr:** 2021 | **arXiv-ID:** — | **Link:** https://aclanthology.org/2021.nllp-1.13/
    - **Venue:** NLLP Workshop @ EMNLP 2021 | **Code-Repo:** https://github.com/lavis-nlp/gerdalir

13. **Making a MIRACL: Multilingual Information Retrieval Across a Continuum of Languages**
    - **Autoren:** Xinyu Zhang, Nandan Thakur, Odunayo Ogundepo, Ehsan Kamalloo, David Alfonso-Hermelo, Xiaoguang Li, Qun Liu, Mehdi Rezagholizadeh, Jimmy Lin
    - **Jahr:** 2022/2023 | **arXiv-ID:** `arXiv:2210.09984` | **Link:** https://arxiv.org/abs/2210.09984
    - **Venue:** TACL 2023 | **Code-Repo:** https://github.com/project-miracl/miracl

14. **mMARCO: A Multilingual Version of the MS MARCO Passage Ranking Dataset**
    - **Autoren:** Luiz Bonifacio, Vitor Jeronymo, Hugo Queiroz Abonizio, Israel Campiotti, Marzieh Fadaee, Roberto Lotufo, Rodrigo Nogueira
    - **Jahr:** 2021 | **arXiv-ID:** `arXiv:2108.13897` | **Link:** https://arxiv.org/abs/2108.13897
    - **Venue:** arXiv Preprint | **Code-Repo:** https://github.com/unicamp-dl/mMARCO

15. **MMTEB: Massive Multilingual Text Embedding Benchmark**
    - **Autoren:** Kenneth Enevoldsen, Isaac Chung, Imene Kerboua, et al. (u. a. Niklas Muennighoff)
    - **Jahr:** 2025 | **arXiv-ID:** `arXiv:2502.13595` | **Link:** https://arxiv.org/abs/2502.13595
    - **Venue:** ICLR 2025 (arXiv 2025) | **Code-Repo:** https://github.com/embeddings-benchmark/mteb

16. **jina-embeddings-v3: Multilingual Embeddings With Task LoRA**
    - **Autoren:** Saba Sturua, Isabelle Mohr, Mohammad Kalim Akram, Michael Günther, Bo Wang, Markus Krimmel, Feng Wang, Georgios Mastrapas, Andreas Koukounas, Nan Wang, Han Xiao
    - **Jahr:** 2024 | **arXiv-ID:** `arXiv:2409.10173` | **Link:** https://arxiv.org/abs/2409.10173
    - **Venue:** arXiv Technical Report | **Code-Repo:** https://huggingface.co/jinaai/jina-embeddings-v3

17. **Multilingual E5 Text Embeddings: A Technical Report**
    - **Autoren:** Liang Wang, Nan Yang, Xiaolong Huang, Linjun Yang, Rangan Majumder, Furu Wei
    - **Jahr:** 2024 | **arXiv-ID:** `arXiv:2402.05672` | **Link:** https://arxiv.org/abs/2402.05672
    - **Venue:** arXiv Technical Report | **Code-Repo:** https://huggingface.co/intfloat/multilingual-e5-large

### Block E: Chunking, Kontextkonstruktion und Token-Budget

1. **Rethinking Chunk Size For Long-Document Retrieval: A Multi-Dataset Analysis**  
   *Autoren:* Sinchana Ramakanth Bhat, Max Rudat, Jannis Spiekermann, Nicolas Flores-Herr (Fraunhofer IAIS) | *Jahr:* 2025 | *arXiv:* `2505.21700` | *Link:* https://arxiv.org/abs/2505.21700 | *Venue:* arXiv Preprint | *Code-Repo:* nicht verifiziert.
2. **Is Semantic Chunking Worth the Computational Cost?**  
   *Autoren:* Renyi Qu, Ruixuan Tu, Forrest Bao (Vectara, UW–Madison) | *Jahr:* 2024 | *arXiv:* `2410.13070` | *Link:* https://arxiv.org/abs/2410.13070 | *Venue:* Findings of NAACL 2025 | *Code-Repo:* nicht verifiziert.
3. **Dense X Retrieval: What Retrieval Granularity Should We Use?**  
   *Autoren:* Tong Chen, Hongwei Wang, Sihao Chen, Wenhao Yu, Kaixin Ma, Xinran Zhao, Hongming Zhang, Dong Yu | *Jahr:* 2023 | *arXiv:* `2312.06648` | *Link:* https://arxiv.org/abs/2312.06648 | *Venue:* EMNLP 2024 | *Code-Repo:* https://github.com/chentong0/factoid-wiki (nicht weiter verifiziert).
4. **Mix-of-Granularity: Optimize the Chunking Granularity for Retrieval-Augmented Generation**  
   *Autoren:* Zhong et al. | *Jahr:* 2024 | *arXiv:* `2406.00456` | *Link:* https://arxiv.org/abs/2406.00456 | *Venue:* COLING 2025 | *Code-Repo:* nicht verifiziert.
5. **LumberChunker: Long-Form Narrative Document Segmentation**  
   *Autoren:* André V. Duarte et al. | *Jahr:* 2024 | *arXiv:* `2406.17526` | *Link:* https://arxiv.org/abs/2406.17526 | *Venue:* EMNLP 2024 | *Code-Repo:* nicht verifiziert.
6. **Introducing Contextual Retrieval**  
   *Autoren:* Anthropic | *Jahr:* 2024 | *arXiv:* keine (Tech-Report/Blog) | *Link:* https://www.anthropic.com/news/contextual-retrieval | *Venue:* Anthropic Engineering Blog | *Code-Repo:* Anthropic Cookbook (GitHub).
7. **Reconstructing Context: Evaluating Advanced Chunking Strategies for Retrieval-Augmented Generation**  
   *Autoren:* Carlo Merola, Jaspinder Singh (University of Bologna) | *Jahr:* 2025 | *arXiv:* `2504.19754` | *Link:* https://arxiv.org/abs/2504.19754 | *Venue:* ECIR 2025 | *Code-Repo:* nicht verifiziert.
8. **Late Chunking: Contextual Chunk Embeddings Using Long-Context Embedding Models**  
   *Autoren:* Michael Günther, Isabelle Mohr, Daniel James Williams, Bo Wang, Han Xiao (Jina AI) | *Jahr:* 2024 | *arXiv:* `2409.04701` | *Link:* https://arxiv.org/abs/2409.04701 | *Venue:* arXiv Preprint | *Code-Repo:* https://github.com/jina-ai/late-chunking.
9. **Diversity Enhances an LLM's Performance in RAG and Long-context Task**  
   *Autoren:* nicht verifiziert | *Jahr:* 2025 | *arXiv:* `2502.09017` | *Link:* https://arxiv.org/abs/2502.09017 | *Venue:* arXiv Preprint | *Code-Repo:* nicht verifiziert.
10. **Considering Length Diversity in Retrieval-Augmented Summarization**  
    *Autoren:* nicht verifiziert | *Jahr:* 2025 | *arXiv:* `2503.09249` | *Link:* https://arxiv.org/abs/2503.09249 | *Venue:* Findings of NAACL 2025 | *Code-Repo:* nicht verifiziert.
11. **Better RAG using Relevant Information Gain**  
    *Autoren:* nicht verifiziert | *Jahr:* 2024 | *arXiv:* `2407.12101` | *Link:* https://arxiv.org/abs/2407.12101 | *Venue:* EMNLP 2024 | *Code-Repo:* nicht verifiziert.
12. **Lost in the Middle: How Language Models Use Long Contexts**  
    *Autoren:* Nelson F. Liu, Kevin Lin, John Hewitt, Ashwin Paranjape, Michele Bevilacqua, Fabio Petroni, Percy Liang | *Jahr:* 2023 | *arXiv:* `2307.03172` | *Link:* https://arxiv.org/abs/2307.03172 | *Venue:* TACL 2024 | *Code-Repo:* https://github.com/nelson-liu/lost-in-the-middle.
13. **Found in the Middle: Calibrating Positional Attention Bias Improves Long Context Utilization**  
    *Autoren:* nicht verifiziert | *Jahr:* 2024 | *arXiv:* `2403.04797` | *Link:* https://arxiv.org/abs/2403.04797 | *Venue:* arXiv Preprint | *Code-Repo:* nicht verifiziert.
14. **Lost in the Middle: An Emergent Property from Information Retrieval Demands in LLMs**  
    *Autoren:* nicht verifiziert | *Jahr:* 2025 | *arXiv:* `2510.10276` | *Link:* https://arxiv.org/abs/2510.10276 | *Venue:* arXiv Preprint | *Code-Repo:* nicht verifiziert.
15. **Prompt Cache: Modular Attention Reuse for Low-Latency Inference**  
    *Autoren:* In Gim, Guojun Chen, Seung-seob Lee, Nikhil Sarda, Anurag Khandelwal, Lin Zhong | *Jahr:* 2023 | *arXiv:* `2311.04934` | *Link:* https://arxiv.org/abs/2311.04934 | *Venue:* MLSys 2024 | *Code-Repo:* nicht verifiziert.
16. **RAGCache: Efficient Knowledge Caching for Retrieval-Augmented Generation**  
    *Autoren:* Chao Jin, Zili Zhang, Xuanlin Jiang, Fangyue Liu, Xin Liu, Xuanzhe Liu, Xin Jin | *Jahr:* 2024 | *arXiv:* `2404.12457` | *Link:* https://arxiv.org/abs/2404.12457 | *Venue:* arXiv Preprint | *Code-Repo:* nicht verifiziert.
17. **CacheBlend: Fast Large Language Model Serving for RAG with Cached Knowledge Fusion**  
    *Autoren:* Jiayi Yao, Hanchen Li, Yuhan Liu, Siddhant Ray, Yihua Cheng, Qizheng Zhang, Kuntai Du, Shan Lu, Junchen Jiang | *Jahr:* 2024 | *arXiv:* `2405.16444` | *Link:* https://arxiv.org/abs/2405.16444 | *Venue:* ACM EuroSys 2025 (Best Paper) | *Code-Repo:* https://github.com/LMCache/LMCache.
18. **TurboRAG: Accelerating Retrieval-Augmented Generation with Precomputed KV Caches for Chunked Text**  
    *Autoren:* Songshuo Lu, Hua Wang, Yutian Rong, Zhi Chen, Yaohua Tang | *Jahr:* 2024 | *arXiv:* `2410.07590` | *Link:* https://arxiv.org/abs/2410.07590 | *Venue:* arXiv Preprint | *Code-Repo:* nicht verifiziert.
19. **Provence: efficient and robust context pruning for retrieval-augmented generation**  
    *Autoren:* Nadezhda Chirkova, Thibault Formal, Vassilina Nikoulina, Stéphane Clinchant (NAVER LABS Europe) | *Jahr:* 2025 | *arXiv:* `2501.16214` | *Link:* https://arxiv.org/abs/2501.16214 | *Venue:* ICLR 2025 | *Code-Repo:* HuggingFace (`naver/provence-reranker-debertav3-v1`).
20. **RECOMP: Improving Retrieval-Augmented LMs with Compression and Selective Augmentation**  
    *Autoren:* Fangyuan Xu, Weijia Shi, Eunsol Choi | *Jahr:* 2023 | *arXiv:* `2310.04408` | *Link:* https://arxiv.org/abs/2310.04408 | *Venue:* ICLR 2024 | *Code-Repo:* nicht verifiziert.
21. **LongLLMLingua: Accelerating and Enhancing LLMs in Long Context Scenarios via Prompt Compression**  
    *Autoren:* Huiqiang Jiang, Qianhui Wu, Xufang Luo, Dongsheng Li, Chin-Yew Lin, Yuqing Yang, Lili Qiu (Microsoft Research) | *Jahr:* 2023 | *arXiv:* `2310.06839` | *Link:* https://arxiv.org/abs/2310.06839 | *Venue:* ACL 2024 | *Code-Repo:* https://github.com/microsoft/LLMLingua.
22. **EXIT: Extractive Context Compression for Efficient Retrieval-Augmented Generation**  
    *Autoren:* nicht verifiziert | *Jahr:* 2024 | *arXiv:* `2412.12559` | *Link:* https://arxiv.org/abs/2412.12559 | *Venue:* arXiv Preprint | *Code-Repo:* nicht verifiziert.
23. **Language Model Tokenizers Introduce Unfairness Between Languages**  
    *Autoren:* Aleksandar Petrov, Emanuele La Malfa, Philip H. S. Torr, Adel Bibi (University of Oxford) | *Jahr:* 2023 | *arXiv:* `2305.15425` | *Link:* https://arxiv.org/abs/2305.15425 | *Venue:* NeurIPS 2023 | *Code-Repo:* nicht verifiziert.
24. **Tokenizer Choice For LLM Training: Negligible or Crucial?**  
    *Autoren:* Mehdi Ali, Michael Fromm, Klaudia Thellmann et al. (Fraunhofer IAIS, Lamarr Institute) | *Jahr:* 2023 | *arXiv:* `2310.08754` | *Link:* https://arxiv.org/abs/2310.08754 | *Venue:* Findings of NAACL 2024 | *Code-Repo:* nicht verifiziert.

### Block F: Graph-gestütztes Retrieval

1. **From Local to Global: A Graph RAG Approach to Query-Focused Summarization**  
   - **Autoren:** Darren Edge, Ha Trinh, Newman Cheng, Joshua Bradley, Alex Chao, Apurva Mody, Steven Truitt, Jonathan Larson  
   - **Jahr / Venue:** 2024, arXiv Preprint  
   - **arXiv-ID / Link:** `arXiv:2404.16130` — https://arxiv.org/abs/2404.16130  
   - **Code-Repo:** nicht verifiziert (Microsoft GraphRAG)

2. **HippoRAG: Neurobiologically Inspired Long-Term Memory for Large Language Models**  
   - **Autoren:** Bernal Jiménez Gutiérrez, Yiheng Shu, Yu Gu, Michihiro Yasunaga, Yu Su  
   - **Jahr / Venue:** 2024, NeurIPS 2024 (Advances in Neural Information Processing Systems 37)  
   - **arXiv-ID / Link:** `arXiv:2405.14831` — https://arxiv.org/abs/2405.14831  
   - **Code-Repo:** nicht verifiziert (OSU-NLP-Group/HippoRAG)

3. **LightRAG: Simple and Fast Retrieval-Augmented Generation**  
   - **Autoren:** HKUDS (Einzelnamen nicht verifiziert)  
   - **Jahr / Venue:** 2024, arXiv Preprint  
   - **arXiv-ID / Link:** `arXiv:2410.05779` — https://arxiv.org/abs/2410.05779  
   - **Code-Repo:** nicht verifiziert (HKUDS/LightRAG)

4. **MiniRAG: Towards Extremely Simple Retrieval-Augmented Generation**  
   - **Autoren:** Tianyu Fan, Jingyuan Wang, Xubin Ren, Chao Huang  
   - **Jahr / Venue:** 2025, arXiv Preprint  
   - **arXiv-ID / Link:** `arXiv:2501.06713` — https://arxiv.org/abs/2501.06713  
   - **Code-Repo:** nicht verifiziert (HKUDS/MiniRAG)

5. **RAG vs. GraphRAG: A Systematic Evaluation and Key Insights**  
   - **Autoren:** Haoyu Han, Yu Wang, Harry Shomer, Yongjia Lei, Kai Guo, Zhigang Hua, Bo Long, Hui Liu, Jiliang Tang  
   - **Jahr / Venue:** 2025, arXiv Preprint  
   - **arXiv-ID / Link:** `arXiv:2502.11371` — https://arxiv.org/abs/2502.11371  
   - **Code-Repo:** nicht verifiziert

6. **From RAG to Memory: Non-Parametric Continual Learning for Large Language Models (HippoRAG 2)**  
   - **Autoren:** Bernal Jiménez Gutiérrez, Yiheng Shu, Weijian Qi, Sizhe Zhou, Yu Su  
   - **Jahr / Venue:** 2025, ICML 2025  
   - **arXiv-ID / Link:** `arXiv:2502.14802` — https://arxiv.org/abs/2502.14802  
   - **Code-Repo:** nicht verifiziert (OSU-NLP-Group/HippoRAG)

7. **E²GraphRAG: Streamlining Graph-based RAG for High Efficiency and Effectiveness**  
   - **Autoren:** Yibo Zhao et al.  
   - **Jahr / Venue:** 2025, TheWebConf 2025 (`2409.05591`) / arXiv Update (`2505.24226`)  
   - **arXiv-ID / Link:** `arXiv:2505.24226` — https://arxiv.org/abs/2505.24226  
   - **Code-Repo:** nicht verifiziert

8. **When to use Graphs in RAG: A Comprehensive Analysis for Graph Retrieval-Augmented Generation (GraphRAG-Bench)**  
   - **Autoren:** Zhishang Xiang, Chuanjie Wu, Qinggang Zhang, Shengyuan Chen, Zijin Hong, Xiao Huang, Jinsong Su  
   - **Jahr / Venue:** 2025, ICLR  
   - **arXiv-ID / Link:** `arXiv:2506.05690` — https://arxiv.org/abs/2506.05690  
   - **Code-Repo:** https://github.com/GraphRAG-Bench/GraphRAG-Benchmark

9. **Efficient Knowledge Graph Construction and Retrieval from Unstructured Text for Large-Scale RAG Systems**  
   - **Autoren:** Congmin Min, Rhea Mathew, Joyce Pan, Sahil Bansal, Abbas Keshavarzi, Amar Viswanathan Kannan  
   - **Jahr / Venue:** 2025, CIKM 2025  
   - **arXiv-ID / Link:** `arXiv:2507.03226` — https://arxiv.org/abs/2507.03226  
   - **Code-Repo:** nicht verifiziert

10. **LinearRAG: Linear Graph Retrieval Augmented Generation on Large-scale Corpora**  
    - **Autoren:** Luyao Zhuang, Shengyuan Chen, Yilin Xiao, Huachi Zhou, Yujing Zhang, Hao Chen, Qinggang Zhang, Xiao Huang  
    - **Jahr / Venue:** 2025, ICLR 2026  
    - **arXiv-ID / Link:** `arXiv:2510.10114` — https://arxiv.org/abs/2510.10114  
    - **Code-Repo:** nicht verifiziert

### Block G: Agentengedächtnis, Zeit und Aktualität

1. **LongMemEval: Benchmarking Chat Assistants on Long-Term Interactive Memory**  
   - **Autoren:** Di Wu, Hongwei Wang, Wenhao Yu, Yuwei Zhang, Kai-Wei Chang, Dong Yu (UCLA, Tencent AI Lab)  
   - **Jahr / Venue:** 2024 / ICLR 2025  
   - **arXiv-ID & Link:** `2410.10813` — https://arxiv.org/abs/2410.10813  
   - **Code-Repo:** https://github.com/xiaowu0162/LongMemEval

2. **Evaluating Very Long-Term Conversational Memory of LLM Agents (LoCoMo)**  
   - **Autoren:** Adyasha Maharana, Dong-Ho Lee, Sergey Tulyakov, Mohit Bansal, Francesco Barbieri, Yuwei Fang  
   - **Jahr / Venue:** 2024 / ACL 2024  
   - **arXiv-ID & Link:** `2402.17753` — https://arxiv.org/abs/2402.17753  
   - **Code-Repo:** https://github.com/snap-research/locomo

3. **Zep: A Temporal Knowledge Graph Architecture for Agent Memory**  
   - **Autoren:** Preston Rasmussen et al. *(vollständige Autorenliste: nicht verifiziert)*  
   - **Jahr / Venue:** 2025 / arXiv Preprint  
   - **arXiv-ID & Link:** `2501.13956` — https://arxiv.org/abs/2501.13956  
   - **Code-Repo:** https://github.com/getzep/graphiti *(Graphiti-Engine)*

4. **Mem0: Building Production-Ready AI Agents with Scalable Long-Term Memory**  
   - **Autoren:** Prateek Chhikara, Dev Khant, Saket Aryan, Taranjeet Singh, Deshraj Yadav  
   - **Jahr / Venue:** 2025 / arXiv Preprint  
   - **arXiv-ID & Link:** `2504.19413` — https://arxiv.org/abs/2504.19413  
   - **Code-Repo:** https://github.com/mem0ai/mem0

5. **A-Mem: Agentic Memory for LLM Agents**  
   - **Autoren:** Wujiang Xu, Zujie Liang, Kai Mei, Hang Gao, Juntao Tan, Yongfeng Zhang  
   - **Jahr / Venue:** 2025 / arXiv Preprint  
   - **arXiv-ID & Link:** `2502.12110` — https://arxiv.org/abs/2502.12110  
   - **Code-Repo:** *nicht verifiziert*

6. **Memory OS of AI Agent (MemoryOS)**  
   - **Autoren:** Jiazheng Kang, Mingming Ji, Zhe Zhao, Ting Bai  
   - **Jahr / Venue:** 2025 / arXiv Preprint  
   - **arXiv-ID & Link:** `2506.06326` — https://arxiv.org/abs/2506.06326  
   - **Code-Repo:** *nicht verifiziert*

7. **MemGPT: Towards LLMs as Operating Systems**  
   - **Autoren:** Charles Packer, Sarah Wooders, Kevin Lin, Vivian Fang, Shishir G. Patil, Ion Stoica, Joseph E. Gonzalez  
   - **Jahr / Venue:** 2023 / arXiv Preprint (CoRR)  
   - **arXiv-ID & Link:** `2310.08560` — https://arxiv.org/abs/2310.08560  
   - **Code-Repo:** https://github.com/cpacker/MemGPT (heute Letta)

8. **A Survey on the Memory Mechanism of Large Language Model based Agents**  
   - **Autoren:** Zeyu Zhang, Xiaohe Bo, Chen Ma, Rui Li, Xu Chen, Quanyu Dai, Jieming Zhu, Zhenhua Dong, Ji-Rong Wen  
   - **Jahr / Venue:** 2024 / ACM Transactions on Information Systems (TOIS)  
   - **arXiv-ID & Link:** `2404.13501` — https://arxiv.org/abs/2404.13501  
   - **Code-Repo:** *nicht verifiziert*

9. **Memory in the Age of AI Agents: A Survey — Forms, Functions and Dynamics**  
   - **Autoren:** Yuyang Hu, Shichun Liu, Yanwei Yue, Guibin Zhang et al.  
   - **Jahr / Venue:** 2025 / arXiv Preprint  
   - **arXiv-ID & Link:** `2512.13564` — https://arxiv.org/abs/2512.13564  
   - **Code-Repo:** *nicht verifiziert*

10. **MRAG: A Modular Retrieval Framework for Time-Sensitive Question Answering (TempRAGEval)**  
    - **Autoren:** Siyue Zhang, Yuxiang Xue, Yiming Zhang, Xiaobao Wu, Anh Tuan Luu, Chen Zhao  
    - **Jahr / Venue:** 2024 (v2 2025) / Findings of EMNLP 2025  
    - **arXiv-ID & Link:** `2412.15540` — https://arxiv.org/abs/2412.15540  
    - **Code-Repo:** *nicht verifiziert*

11. **T-GRAG: A Dynamic GraphRAG Framework for Resolving Temporal Conflicts and Redundancy in Knowledge Retrieval**  
    - **Autoren:** Dong Li, Yichen Niu, Ying Ai, Xiang Zou, Biqing Qi, Jianxing Liu  
    - **Jahr / Venue:** 2025 / arXiv Preprint  
    - **arXiv-ID & Link:** `2508.01680` — https://arxiv.org/abs/2508.01680  
    - **Code-Repo:** *nicht verifiziert*

12. **RAG Meets Temporal Graphs: Time-Sensitive Modeling and Retrieval for Evolving Knowledge (TG-RAG)**  
    - **Autoren:** Jiale Han, Austin Cheung, Yubai Wei, Zheng Yu, Xusheng Wang, Bing Zhu, Yi Yang  
    - **Jahr / Venue:** 2025 / arXiv Preprint  
    - **arXiv-ID & Link:** `2510.13590` — https://arxiv.org/abs/2510.13590  
    - **Code-Repo:** *nicht verifiziert*

13. **The Magnitude Mirage: Rethinking Confidence for Reasoning-Intensive Retrieval**  
    - **Autoren:** Jamie Holdcroft, Abdelrahman Abdallah, Adam Jatowt  
    - **Jahr / Venue:** 2026 / arXiv Preprint  
    - **arXiv-ID & Link:** `2609.15578` — https://arxiv.org/abs/2609.15578  
    - **Code-Repo:** *nicht verifiziert*

14. **Sufficient Context: A New Lens on Retrieval Augmented Generation Systems**  
    - **Autoren:** Hailey Joren et al. (UC San Diego, Duke University, Google Research)  
    - **Jahr / Venue:** 2024 / arXiv Preprint  
    - **arXiv-ID & Link:** `2411.06037` — https://arxiv.org/abs/2411.06037  
    - **Code-Repo:** *nicht verifiziert*

15. **AbstentionBench: Reasoning LLMs Fail on Unanswerable Questions**  
    - **Autoren:** Polina Kirichenko et al. (Meta/FAIR et al.)  
    - **Jahr / Venue:** 2025 / arXiv Preprint  
    - **arXiv-ID & Link:** `2506.09038` — https://arxiv.org/abs/2506.09038  
    - **Code-Repo:** *nicht verifiziert*

16. **Adaptive-RAG: Learning to Adapt Retrieval-Augmented Large Language Models through Question Complexity**  
    - **Autoren:** Soyeong Jeong et al. (KAIST)  
    - **Jahr / Venue:** 2024 / arXiv Preprint  
    - **arXiv-ID & Link:** `2403.14403` — https://arxiv.org/abs/2403.14403  
    - **Code-Repo:** *nicht verifiziert*

17. **SemDeDup: Data-efficient learning at web-scale through semantic deduplication**  
    - **Autoren:** Amro Abbas, Kushal Tirumala, Dániel Simig, Surya Ganguli, Ari S. Morcos  
    - **Jahr / Venue:** 2023 / arXiv Preprint  
    - **arXiv-ID & Link:** `2303.09540` — https://arxiv.org/abs/2303.09540  
    - **Code-Repo:** *nicht verifiziert*

### Block H: Storage-Engine, Konsistenz und Absturzsicherheit

1. **All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications**
   * *Autoren:* Thanumalayan Sankaranarayana Pillai, Vijay Chidambaram, Ramnatthan Alagappan, Samer Al-Kiswany, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
   * *Jahr / Venue:* 2014, USENIX OSDI '14
   * *arXiv-ID / Link:* kein arXiv; [USENIX OSDI '14](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai)
   * *Code-Repo:* ALICE / BOB (UW–Madison)
2. **Can Applications Recover from fsync Failures?**
   * *Autoren:* Anthony Rebello, Yuvraj Patel, Ramnatthan Alagappan, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
   * *Jahr / Venue:* 2020, USENIX ATC '20 (erweitert in ACM TOS)
   * *arXiv-ID / Link:* kein arXiv; [USENIX ATC '20](https://www.usenix.org/conference/atc20/presentation/rebello)
3. **Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing (CrashMonkey & ACE)**
   * *Autoren:* Jayashree Mohan, Ashlie Martinez, Soujanya Ponnapalli, Pandian Raju, Vijay Chidambaram
   * *Jahr / Venue:* 2018, USENIX OSDI '18
   * *arXiv-ID / Link:* `arXiv:1810.02904` — [https://arxiv.org/abs/1810.02904](https://arxiv.org/abs/1810.02904)
   * *Code-Repo:* GitHub (`utsaslab/crashmonkey`)
4. **VBASE: Unifying Online Vector Similarity Search and Relational Queries via Relaxed Monotonicity**
   * *Autoren:* Qianxi Zhang, Shuotao Xu, Qi Chen, Guoxin Sui, Jiadong Xie, Zhizhen Cai, Yaoqi Chen, Yinxuan He, Yuqing Yang, Fan Yang, Mao Yang, Lidong Zhou
   * *Jahr / Venue:* 2023, USENIX OSDI '23
   * *arXiv-ID / Link:* kein arXiv; [USENIX OSDI '23](https://www.usenix.org/conference/osdi23/presentation/zhang-qianxi)
   * *Code-Repo:* Microsoft `MSVBASE` (GitHub)
5. **Manu: A Cloud Native Vector Database Management System**
   * *Autoren:* Rentong Guo, Xiaofan Luan, Long Xiang, Xiao Yan, Xiaomeng Yi, Jigao Luo, Qianya Cheng, Weizhi Xu, Jiarui Luo, Frank Liu, Zhenshan Cao, Yanliang Qiao, Ting Wang, Bo Tang, Charles Xie
   * *Jahr / Venue:* 2022, PVLDB Vol. 15, No. 12
   * *arXiv-ID / Link:* `arXiv:2206.13843` — [https://arxiv.org/abs/2206.13843](https://arxiv.org/abs/2206.13843)
   * *Code-Repo:* Milvus (`milvus-io/milvus`)
6. **REMIX: Efficient Range Query for LSM-trees**
   * *Autoren:* Wenshao Zhong, Chen Chen, Xingbo Wu, Song Jiang
   * *Jahr / Venue:* 2021, USENIX FAST '21
   * *arXiv-ID / Link:* `arXiv:2101.10375` — [https://arxiv.org/abs/2101.10375](https://arxiv.org/abs/2101.10375)
   * *Code-Repo:* RemixDB (GitHub)
7. **SuRF: Practical Range Query Filtering with Fast Succinct Tries**
   * *Autoren:* Huanchen Zhang, Hyeontaek Lim, Viktor Leis, David G. Andersen, Michael Kaminsky, Kimberly Keeton, Andrew Pavlo
   * *Jahr / Venue:* 2018, ACM SIGMOD '18
   * *arXiv-ID / Link:* kein arXiv; DOI `10.1145/3183713.3196931`
8. **Rosetta: A Robust Space-Time Optimized Range Filter for Key-Value Stores**
   * *Autoren:* Siqiang Luo, Subhadeep Sarkar, Niv Dayan, Stratos Idreos
   * *Jahr / Venue:* 2020, ACM SIGMOD '20
   * *arXiv-ID / Link:* kein arXiv; DOI `10.1145/3318464.3389731`
9. **Grafite: Taming Adversarial Queries with Optimal Range Filters**
   * *Autoren:* Marco Costa, Paolo Ferragina, Giorgio Vinciguerra
   * *Jahr / Venue:* 2023/2024, arXiv / SIGMOD '24
   * *arXiv-ID / Link:* `arXiv:2311.15380` — [https://arxiv.org/abs/2311.15380](https://arxiv.org/abs/2311.15380)
10. **GRF: A Global Range Filter for LSM-Trees with Shape Encoding**
    * *Autoren:* Hengrui Wang, Te Guo, Junzhao Yang, Huanchen Zhang
    * *Jahr / Venue:* 2024, ACM SIGMOD '24 (*Proc. ACM Manag. Data*, Vol. 2, No. 3, Art. 141)
    * *arXiv-ID / Link:* kein arXiv; DOI `10.1145/3654944` — [https://doi.org/10.1145/3654944](https://doi.org/10.1145/3654944)
11. **Oasis: An Optimal Disjoint Segmented Learned Range Filter**
    * *Autoren:* Guanduo Chen et al.
    * *Jahr / Venue:* 2024, PVLDB Vol. 17, No. 8
    * *arXiv-ID / Link:* kein arXiv; DOI `10.14778/3659437.3659447`
12. **Memento Filter: A Fast, Dynamic, and Robust Range Filter**
    * *Autoren:* Niv Dayan et al. (arXiv Aug 2024)
    * *Jahr / Venue:* 2024, arXiv
    * *arXiv-ID / Link:* `arXiv:2408.05625` — [https://arxiv.org/abs/2408.05625](https://arxiv.org/abs/2408.05625)
13. **WiscKey: Separating Keys from Values in SSD-conscious Storage**
    * *Autoren:* Lanyue Lu, Thanumalayan Sankaranarayana Pillai, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
    * *Jahr / Venue:* 2016, USENIX FAST '16
    * *arXiv-ID / Link:* kein arXiv; [USENIX FAST '16](https://www.usenix.org/conference/fast16/technical-sessions/presentation/lu)
14. **Lethe: A Tunable Delete-Aware LSM Engine**
    * *Autoren:* Subhadeep Sarkar, Tarikul Islam Papon, Dimitris Staratzis, Manos Athanassoulis
    * *Jahr / Venue:* 2020, ACM SIGMOD '20
    * *arXiv-ID / Link:* `arXiv:2006.04777` — [https://arxiv.org/abs/2006.04777](https://arxiv.org/abs/2006.04777)
15. **Don't Forget Range Delete! Enhancing LSM-based Key-Value Stores with More Compatible Lookups and Deletes (GLORAN)**
    * *Autoren:* Fan Wang, Dingheng Mo, Siqiang Luo
    * *Jahr / Venue:* 2025, arXiv
    * *arXiv-ID / Link:* `arXiv:2511.06061` — [https://arxiv.org/abs/2511.06061](https://arxiv.org/abs/2511.06061)
16. **SIEVE is Simpler than LRU: an Efficient Turn-Key Eviction Algorithm for Web Caches**
    * *Autoren:* Yazhuo Zhang, Juncheng Yang, Yao Yue, Ymir Vigfusson, K. V. Rashmi
    * *Jahr / Venue:* 2024, USENIX NSDI '24 (Best Paper / Community Award)
    * *arXiv-ID / Link:* [USENIX NSDI '24](https://www.usenix.org/conference/nsdi24/presentation/zhang-yazhuo) (verwandtes arXiv-Manuskript: `arXiv:2404.16219`)
    * *Code-Repo:* GitHub (`cacheMon/NSDI24-SIEVE`, `libCacheSim`)
17. **FIFO Queues are All You Need for Cache Eviction (S3-FIFO)**
    * *Autoren:* Juncheng Yang, Yazhuo Zhang, Ziyue Qiu, Yao Yue, K. V. Rashmi
    * *Jahr / Venue:* 2023, ACM SOSP '23
    * *arXiv-ID / Link:* DOI `10.1145/3600006.3613147` — [https://doi.org/10.1145/3600006.3613147](https://doi.org/10.1145/3600006.3613147)
    * *Code-Repo:* GitHub (`libCacheSim`)
18. **SILK: Preventing Latency Spikes in Log-Structured Merge Key-Value Stores**
    * *Autoren:* Oana Balmau, Florin Dinu, Willy Zwaenepoel, Karan Gupta, Ravishankar Chandhiramoorthi, Diego Didona
    * *Jahr / Venue:* 2019, USENIX ATC '19 (Best Paper Award)
    * *arXiv-ID / Link:* kein arXiv; [USENIX ATC '19](https://www.usenix.org/conference/atc19/presentation/balmau)
19. **ADOC: Automatically Harmonizing Dataflow Between Components in Log-Structured Key-Value Stores for Improved Performance**
    * *Autoren:* Jinghuan Yu, Sam H. Noh, Young-ri Choi, Chun Jason Xue
    * *Jahr / Venue:* 2023, USENIX FAST '23
    * *arXiv-ID / Link:* kein arXiv; [USENIX FAST '23](https://www.usenix.org/conference/fast23/presentation/yu)
20. **vLSM: Low tail latency and I/O amplification in LSM-based KV stores**
    * *Autoren:* Giorgos Xanthakis, Antonios Katsarakis, Giorgos Saloustros, Angelos Bilas
    * *Jahr / Venue:* 2024, arXiv
    * *arXiv-ID / Link:* `arXiv:2407.15581` — [https://arxiv.org/abs/2407.15581](https://arxiv.org/abs/2407.15581)
21. **FoundationDB: A Distributed Unbundled Transactional Key Value Store**
    * *Autoren:* Jingyu Zhou, Meng Xu, Alexander Shraer, Bala Namasivayam, Alex Miller, Evan Tschannen, Steve Atherton, Andrew J. Beamon, Rusty Sears, John Leach et al.
    * *Jahr / Venue:* 2021, ACM SIGMOD '21, pp. 2653–2666
    * *arXiv-ID / Link:* DOI `10.1145/3448016.3457559` — [https://www.foundationdb.org/files/fdb-paper.pdf](https://www.foundationdb.org/files/fdb-paper.pdf)
22. **Prefix Siphoning: Exploiting LSM-Tree Range Filters For Information Disclosure** (ergänzend zu H4)
    * *Jahr / Venue:* 2023, USENIX Security '23
    * *arXiv-ID / Link:* `arXiv:2306.04602` — [https://arxiv.org/abs/2306.04602](https://arxiv.org/abs/2306.04602)

### Block I: Löschen, Privatsphäre und Informationslecks

1. **Reliably Erasing Data From Flash-Based Solid State Drives**
   * *Autoren:* Michael Wei, Laura M. Grupp, Frederick E. Spada, Steven Swanson
   * *Jahr:* 2011 | *Venue:* USENIX FAST '11 | *arXiv-ID:* keine (USENIX)
   * *Link:* https://www.usenix.org/conference/fast11/reliably-erasing-data-flash-based-solid-state-drives | *Code-Repo:* keines

2. **SoK: Secure Data Deletion**
   * *Autoren:* Joel Reardon, David Basin, Srdjan Čapkun
   * *Jahr:* 2013 | *Venue:* IEEE Symposium on Security and Privacy (S&P '13), pp. 301–315 | *DOI:* 10.1109/SP.2013.28
   * *Link:* https://doi.org/10.1109/SP.2013.28 | *Code-Repo:* keines

3. **Lethe: A Tunable Delete-Aware LSM Engine**
   * *Autoren:* Subhadeep Sarkar, Tarikul Islam Papon, Dimitris Staratzis, Manos Athanassoulis
   * *Jahr:* 2020 | *Venue:* ACM SIGMOD '20 | *arXiv-ID:* nicht verifiziert (SIGMOD Proceedings)
   * *Link:* https://dl.acm.org/doi/10.1145/3318464.3389757 | *Code-Repo:* nicht verifiziert

4. **Text Embeddings Reveal (Almost) As Much As Text**
   * *Autoren:* John X. Morris, Volodymyr Kuleshov, Vitaly Shmatikov, Alexander M. Rush
   * *Jahr:* 2023 | *Venue:* EMNLP 2023 | *arXiv-ID:* `arXiv:2310.06816`
   * *Link:* https://arxiv.org/abs/2310.06816 | *Code-Repo:* https://github.com/jxmorris12/vec2text (nicht über Websuche separat verifiziert)

5. **Is My Data in Your Retrieval Database? Membership Inference Attacks Against Retrieval Augmented Generation**
   * *Autoren:* Maya Anderson, Guy Amit, Abigail Goldsteen
   * *Jahr:* 2024 | *Venue:* arXiv Preprint (IBM Research) | *arXiv-ID:* `arXiv:2405.20446`
   * *Link:* https://arxiv.org/abs/2405.20446 | *Code-Repo:* nicht verifiziert

6. **When Machine Unlearning Meets Retrieval-Augmented Generation (RAG): Keep Secret or Forget Knowledge?**
   * *Autoren:* nicht verifiziert (arXiv:2410.15267)
   * *Jahr:* 2024 | *Venue:* IEEE Transactions on Dependable and Secure Computing (TDSC) / arXiv | *arXiv-ID:* `arXiv:2410.15267`
   * *Link:* https://arxiv.org/abs/2410.15267 | *Code-Repo:* nicht verifiziert

7. **Safeguarding Privacy of Retrieval Data against Membership Inference Attacks: Is This Query Too Close to Home?**
   * *Autoren:* Yujin Choi, Youngjoo Park, Junyoung Byun, Jaewook Lee, Jinseong Park
   * *Jahr:* 2025 | *Venue:* Findings of EMNLP 2025 | *arXiv-ID:* `arXiv:2505.22061`
   * *Link:* https://arxiv.org/abs/2505.22061 | *Code-Repo:* nicht verifiziert

8. **Auditing Privacy in Multi-Tenant RAG under Account Collusion**
   * *Autoren:* Burnat (vollständige Autorenliste nicht verifiziert)
   * *Jahr:* 2026 | *Venue:* arXiv Preprint | *arXiv-ID:* `arXiv:2605.19847`
   * *Link:* https://arxiv.org/abs/2605.19847 | *Code-Repo:* nicht verifiziert

9. **Ghost Vectors: Soft-Deleted Embeddings Remain Reconstructible in HNSW Vector Databases**
   * *Autoren:* Chandranil Chakraborttii, Jackeline García Alvarado, Sitora Abdulofizova, Shivanshu Dwivedi
   * *Jahr:* 2026 | *Venue:* arXiv Preprint (Trinity College) | *arXiv-ID:* `arXiv:2606.18497`
   * *Link:* https://arxiv.org/abs/2606.18497 | *Code-Repo:* nicht verifiziert

10. **Agent-Assisted Side-Channel Attacks on Non-Prefix KV Cache in RAG** (*SpliceLeak*)
    * *Autoren:* Sun et al. (vollständige Autorenliste nicht verifiziert)
    * *Jahr:* 2026 | *Venue:* arXiv Preprint | *arXiv-ID:* `arXiv:2606.21842`
    * *Link:* https://arxiv.org/abs/2606.21842 | *Code-Repo:* nicht verifiziert

11. **Plaintext Recovery Against Post-Filtering Access Control**
    * *Autoren:* nicht verifiziert
    * *Jahr:* 2026 | *Venue:* USENIX Security / arXiv | *arXiv-ID:* `arXiv:2608.11730` (in einer Suche auch als `2608.12515` referenziert; exakte ID vor Zitation prüfen)
    * *Link:* https://arxiv.org/abs/2608.11730 | *Code-Repo:* nicht verifiziert

### Block J: Sicherheit von RAG

1. **Defending Against Indirect Prompt Injection Attacks With Spotlighting**  
   - **Autoren:** Keegan Hines, Gary Lopez, Matthew Hall, Federico Zarfati, Yonatan Zunger, Emre Kıcıman (Microsoft)  
   - **Jahr:** 2024 | **arXiv-ID:** `arXiv:2403.14720` | **Link:** https://arxiv.org/abs/2403.14720  
   - **Venue:** arXiv Preprint (2024) | **Code-Repo:** nicht verifiziert

2. **StruQ: Defending Against Prompt Injection with Structured Queries**  
   - **Autoren:** Sizhe Chen, Julien Piet, Chawin Sitawarin, David Wagner, Arman Zharmagambetov, Saeed Mahloujifar, Kamalika Chaudhuri, Chuan Guo  
   - **Jahr:** 2024 / 2025 | **arXiv-ID:** `arXiv:2402.06363` | **Link:** https://arxiv.org/abs/2402.06363  
   - **Venue:** USENIX Security Symposium 2025 | **Code-Repo:** nicht verifiziert

3. **SecAlign: Defending Against Prompt Injection with Preference Optimization**  
   - **Autoren:** Sizhe Chen, Arman Zharmagambetov, Saeed Mahloujifar, Kamalika Chaudhuri, David Wagner, Chuan Guo  
   - **Jahr:** 2024 / 2025 | **arXiv-ID:** `arXiv:2410.05451` | **Link:** https://arxiv.org/abs/2410.05451  
   - **Venue:** ACM CCS 2025 | **Code-Repo:** nicht verifiziert

4. **The Instruction Hierarchy: Training LLMs to Prioritize Privileged Instructions**  
   - **Autoren:** Eric Wallace, Kai Xiao, Reimar Leike, Lilian Weng, Johannes Heidecke, Alex Beutel (OpenAI)  
   - **Jahr:** 2024 | **arXiv-ID:** `arXiv:2404.13208` | **Link:** https://arxiv.org/abs/2404.13208  
   - **Venue:** arXiv Preprint (2024) | **Code-Repo:** nicht verifiziert

5. **Benchmarking and Defending Against Indirect Prompt Injection Attacks on Large Language Models (BIPIA)**  
   - **Autoren:** Jingwei Yi et al. (Microsoft)  
   - **Jahr:** 2023 | **arXiv-ID:** `arXiv:2312.14197` | **Link:** https://arxiv.org/abs/2312.14197  
   - **Venue:** arXiv Preprint (2023) | **Code-Repo:** nicht verifiziert

6. **PoisonedRAG: Knowledge Corruption Attacks to Retrieval-Augmented Generation of Large Language Models**  
   - **Autoren:** Wei Zou, Runpeng Geng, Binghui Wang, Jinyuan Jia  
   - **Jahr:** 2024 / 2025 | **arXiv-ID:** `arXiv:2402.07867` | **Link:** https://arxiv.org/abs/2402.07867  
   - **Venue:** 34th USENIX Security Symposium (2025) | **Code-Repo:** nicht verifiziert

7. **BadRAG: Identifying Vulnerabilities in Retrieval Augmented Generation of Large Language Models**  
   - **Autoren:** Jiaqi Xue, Mengxin Zheng, Yebowen Hu, Fei Liu, Xun Chen, Qian Lou  
   - **Jahr:** 2024 | **arXiv-ID:** `arXiv:2406.00083` | **Link:** https://arxiv.org/abs/2406.00083  
   - **Venue:** arXiv Preprint (2024) | **Code-Repo:** nicht verifiziert

8. **Poisoning Retrieval Corpora by Injecting Adversarial Passages**  
   - **Autoren:** Zexuan Zhong, Ziqing Huang, Alexander Wettig, Danqi Chen  
   - **Jahr:** 2023 | **arXiv-ID:** nicht verifiziert | **Link:** ACL Anthology (EMNLP 2023)  
   - **Venue:** EMNLP 2023 | **Code-Repo:** https://github.com/princeton-nlp/corpus-poisoning

9. **TrustRAG: Enhancing Robustness and Trustworthiness in Retrieval-Augmented Generation**  
   - **Autoren:** Huichi Zhou, Kin-Hei Lee, Zhonghao Zhan, Yue Chen, Zhenhao Li, Zhaoyang Wang, Hamed Haddadi, Emine Yilmaz  
   - **Jahr:** 2025 | **arXiv-ID:** `arXiv:2501.00879` | **Link:** https://arxiv.org/abs/2501.00879  
   - **Venue:** arXiv Preprint (2025) | **Code-Repo:** nicht verifiziert

10. **Certifiably Robust RAG against Retrieval Corruption (RobustRAG)**  
    - **Autoren:** Chong Xiang, Tong Wu, Zexuan Zhong, David Wagner, Danqi Chen, Prateek Mittal  
    - **Jahr:** 2024 | **arXiv-ID:** `arXiv:2405.15556` | **Link:** https://arxiv.org/abs/2405.15556  
    - **Venue:** arXiv Preprint (2024) | **Code-Repo:** nicht verifiziert

11. **InjecGuard: Benchmarking and Mitigating Over-defense in Prompt Injection Guardrail Models (publiziert als PIGuard)**  
    - **Autoren:** Hao Li, Xiaogeng Liu, Chaowei Xiao  
    - **Jahr:** 2024 / 2025 | **arXiv-ID:** `arXiv:2410.22770` | **Link:** https://arxiv.org/abs/2410.22770  
    - **Venue:** ACL (als *PIGuard: Prompt Injection Guardrail via Mitigating Overdefense for Free*) | **Code-Repo:** nicht verifiziert

12. **DataSentinel: A Game-Theoretic Detection of Prompt Injection Attacks**  
    - **Autoren:** Yupei Liu, Yuqi Jia, Jinyuan Jia, Dawn Song, Neil Zhenqiang Gong  
    - **Jahr:** 2025 | **arXiv-ID:** `arXiv:2504.11358` | **Link:** https://arxiv.org/abs/2504.11358  
    - **Venue:** IEEE Symposium on Security and Privacy (IEEE S&P) | **Code-Repo:** nicht verifiziert

### Block K: Evaluation und Messmethodik

1. **Ihemelandu, N., & Ekstrand, M. D. (2023).** *Inference at Scale: Significance Testing for Large Search and Recommendation Experiments.* SIGIR '23. arXiv: `arXiv:2305.02461` — https://arxiv.org/abs/2305.02461 (Code-Repo: nicht verifiziert).
2. **Sakai, T. (2016).** *Statistical Significance, Power, and Sample Sizes: A Systematic Review of SIGIR and TOIS, 2006–2015.* SIGIR '16 (sowie *Topic Set Size Design*, Information Retrieval Journal, 2016). Ohne arXiv-ID.
3. **Urbano, J., Lima, H., & Hanjalic, A. (2019).** *Statistical Significance Testing in Information Retrieval: An Empirical Analysis of Type I, Type II and Type III Errors.* SIGIR '19. Ohne arXiv-ID.
4. **Smucker, M. D., Allan, J., & Carterette, B. (2007).** *A Comparison of Statistical Significance Tests for Information Retrieval Evaluation.* CIKM '07. Ohne arXiv-ID.
5. **Thomas, P., Spielman, S., Craswell, N., & Mitra, B. (2023).** *Large Language Models Can Accurately Predict Searcher Preferences.* arXiv: `arXiv:2309.10621` — https://arxiv.org/abs/2309.10621 (Code-Repo: nicht verifiziert).
6. **Rahmani, H. A., Craswell, N., Yilmaz, E., Mitra, B., & Campos, D. (2024).** *Synthetic Test Collections for Retrieval Evaluation.* SIGIR '24. arXiv: `arXiv:2405.07767` — https://arxiv.org/abs/2405.07767 (Code-Repo: nicht verifiziert).
7. **Rahmani, H. A., Yilmaz, E., Craswell, N., Mitra, B., Thomas, P., Clarke, C. L. A., Aliannejadi, M., Siro, C., & Faggioli, G. (2024).** *LLMJudge: LLMs for Relevance Judgments.* LLM4Eval Workshop @ SIGIR '24. arXiv: `arXiv:2408.08896` — https://arxiv.org/abs/2408.08896 (Code-Repo: nicht verifiziert).
8. **Upadhyay, S., Pradeep, R., Thakur, N., Craswell, N., & Lin, J. (2024).** *UMBRELA: UMbrela is the (Open-Source Reproduction of the) Bing RELevance Assessor.* arXiv: `arXiv:2406.06519` — https://arxiv.org/abs/2406.06519 (Code-Repo: Open-Source via GitHub, exakte URL nicht verifiziert).
9. **Upadhyay, S., Pradeep, R., Thakur, N., Campos, D., Craswell, N., Soboroff, I., Dang, H. T., & Lin, J. (2024).** *A Large-Scale Study of Relevance Assessments with Large Language Models: An Initial Look.* arXiv: `arXiv:2411.08275` — https://arxiv.org/abs/2411.08275 (Code-Repo: nicht verifiziert).
10. **Thakur, N., Pradeep, R., Upadhyay, S., Campos, D., Craswell, N., & Lin, J. (2025).** *Support Evaluation for the TREC 2024 RAG Track: Comparing Human versus LLM Judges.* arXiv: `arXiv:2504.15205` — https://arxiv.org/abs/2504.15205 (Code-Repo: nicht verifiziert).
11. **Shi, J., Cai, Y., & Zheng, W. (2025).** *Filtered Approximate Nearest Neighbor Search: A Unified Benchmark and Systematic Experimental Study.* arXiv: `arXiv:2509.07789` — https://arxiv.org/abs/2509.07789 (Code-Repo: nicht verifiziert).
12. **Xiao, W., Zhan, Y., Xi, R., Hou, M., & Liao, J. (2024).** *Enhancing HNSW Index for Real-Time Updates: Addressing Unreachable Points and Performance Degradation.* arXiv: `arXiv:2407.07871` — https://arxiv.org/abs/2407.07871 (Code-Repo: `https://github.com/xwt1/MN-RU`).
13. **Mytkowicz, T., Diwan, A., Hauswirth, M., & Sweeney, P. F. (2009).** *Producing Wrong Data Without Doing Anything Obviously Wrong!* ASPLOS '09. Ohne arXiv-ID.
14. **Kalibera, T., & Jones, R. E. (2013).** *Rigorous Benchmarking in Reasonable Time.* ISMM '13. Ohne arXiv-ID.
15. **Es, S., James, J., Espinosa-Anke, L., & Schockaert, S. (2023).** *RAGAS: Automated Evaluation of Retrieval Augmented Generation.* arXiv: `arXiv:2309.15217` — https://arxiv.org/abs/2309.15217 (Code-Repo: nicht verifiziert).
16. **Saad-Falcon, J., Khattab, O., Potts, C., & Zaharia, M. (2023).** *ARES: An Automated Evaluation Framework for Retrieval-Augmented Generation Systems.* arXiv: `arXiv:2311.09476` — https://arxiv.org/abs/2311.09476 (Code-Repo: nicht verifiziert).
17. **Salemi, A., & Zamani, H. (2024).** *Evaluating Retrieval Quality in Retrieval-Augmented Generation.* SIGIR '24. arXiv: `arXiv:2404.13781` — https://arxiv.org/abs/2404.13781 (Code-Repo: nicht verifiziert).
