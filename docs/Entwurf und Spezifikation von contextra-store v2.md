# Entwurf und Spezifikation von contextra-store v2 (AEGIS-KV) für Physical AI, Robotik und LLM-Agenten

Für ein lokales Langzeitgedächtnis von Robotern und LLM-Agenten unter den harten Grenzen von 128 MiB RAM, 10 Mio. Datensätzen, eingebettetem Flash-Speicher (eMMC, UFS, NVMe ohne Power-Loss-Protection) und strikt sicherem Rust (`#![forbid(unsafe_code)]`, Panic-Freiheit, deterministische Ports) scheitern sowohl klassische Copy-on-Write-B+Bäume als auch unmodifizierte LSM-Engines und bestehende Rust-Kandidaten (`fjall`, `redb`, `SurrealKV`, `Turso`) an mindestens einer harten physikalischen oder architektonischen Grenze. Diese Spezifikation entwirft von Grund auf **AEGIS-KV (****`contextra-store`** **v2)**: eine Epochen-partitionierte **Sealed-WAL-as-VLog**-Architektur mit selektiver Key-Value-Separation (`Key-LSM` für Metadaten und Kleinwerte ≤256 B), einem kryptografisch authentifizierten Ping-Pong-Superblock als alleinigem Commit-Anker für Primärdaten, Schlüssel-Vault und Indizes, zweistufiger Hybrid-Löschung (Einweg-KEK-Ratchet plus fristgebundene FADE-Bereinigung) sowie nativen, diskbasierten **IVF-RaBitQ-LIRE**-Vektor- und **Block-Max-MaxScore**-Volltextindizes. Laut geschlossener Modellrechnung (`[R]`) senkt dieser Entwurf die effektive NAND-Schreibverstärkung im Speicherkern auf **3,0×** (bzw. **3,80–4,25×** inklusive abgeleiteter Vektor- und BM25-Indizes gegenüber geschätzten 21× bei klassischem LSM und 44× bei CoW-B+Bäumen), hält das Gesamtsystem bei 10 Mio. Sätzen unter einem statisch gedeckelten Budget von **112,0 MiB allokiertem RAM** (16,0 MiB Reserve bis 128 MiB) und schließt die zentralen Crash-, `fsync`- und Löschfehlerklassen konstruktiv aus.

  

**Transparenzhinweis zur Projektvorlage (Widerspruch und fehlende Anhänge):** Die im Auftrag aufgeführten zehn Projektdokumente **01 bis 10** lagen zur Auswertung nicht vor, und ein direkter Zugriff auf `https://github.com/tfufuz1/contextra` war nicht möglich. Verifizierter Projektkontext aus dem vorherigen Archiv-Scan umfasst ausschließlich die Workspace-Übersicht von _Contextra_ (Stand 16. Dezember 2026, Commit `4be04da695`, Rust Edition 2021, MSRV 1.89, MIT/Apache-2.0, Crates `contextra`, `contextra-store` mit `MFW5`-WAL/`CSG2`-Segmenten/`CommitSeq`, `contextra-text` mit deutschem Analyzer und Block-Max-WAND, `contextra-vector`/`contextra-simd` mit Flat/SQ8/HNSW/ACORN, `contextra-ingest`, `contextra-engine`, `contextra-crypto`, `contextra-ports`, `contextra-sys`, `contextra-testkit`, `contextra-mcp`, `contextra-cli` sowie öffentliche Operationen wie `verify_erased`, `purge` und `doctor`). Um keinerlei Projektdateien, Funktionen oder Messwerte zu erfinden, sind sämtliche fehlenden Einzeldefinitionen aus den Dokumenten 01–10 (insbesondere die projektspezifische Nummerierung von `RC-1` bis `RC-12`, `P-01` bis `P-15`, `F-01` bis `F-22`, die exakten Gewichte der Bewertungsmatrix aus Datei 10 sowie die wörtlichen Kapitelüberschriften von Datei 10 Abschnitt 6) durchgängig als `[A: Vorlage 01–10 fehlt]` markiert und jeweils mit der konkreten Code-Prüfung oder Messung hinterlegt, die sie beim Abgleich bestätigt oder widerlegt.

  

Die folgende Ausarbeitung liefert sämtliche zwölf Teile einer vollständigen Speicher-Spezifikation byte-genau, nachgerechnet und durch ein systematisches Red-Teaming über alle elf geforderten Angriffsszenarien gehärtet, einschließlich einer ungeschönten Aufstellung aller technischen, physikalischen und rechtlichen Nicht-Garantien.

  

---

## Teil 1: Vorlagenprüfung, Widerspruchsregister und Annahmenkatalog

Eine skeptische Prüfung der Auftragsrandbedingungen gegen den Stand der Speicher- und Systemforschung (Stand Dezember 2026) deckt sieben strukturelle Widersprüche und physikalische Zielkonflikte auf, die vor jeder Format- oder Codeentscheidung bereinigt werden müssen. Gemäß Rangfolge gilt verbindlich: **Auftrag > Datei 10 > Datei 08 > Datei 06 > Datei 05 > übrige Dateien**.

  

### Widerspruchsregister

|**ID**|**Widerspruch / Zielkonflikt**|**Quelle / Ebene**|**Fachliche Bewertung und verbindliche Auflösung**|
|---|---|---|---|
|W-01|Vorgabe „kein Zugriff auf das Repository“ bei gleichzeitigem Verweis auf `https://github.com/tfufuz1/contextra` und fehlenden Anhängen 01–10|Auftrag intern|Auftrag hat Vorrang. Keine Erfindung von Projektcode oder -messwerten; ausschließlich bestätigte Workspace-Struktur genutzt, alle projektspezifischen Kenngrößen als `[A]` mit konkretem Verifikationspfad ausgewiesen.|
|W-02|Doppelbedeutung des Kennzeichens `[V]` („vorgeschlagener Zielwert“ in Datei 10 vs. „per Probe reproduziert“ in Datei 06)|Auftrag / Dok. 06 & 10|Strikt getrennte Notation in dieser Spezifikation: `[V-10]` für Zielwerte, `[V-06]` für reproduzierte Fehlerproben, `[A]` für explizite Annahmen, `[M]` für fremdgemessene Literaturwerte, `[R]` für eigene Nachrechnungen.|
|W-03|10 Mio. Sätze mit Vektorsuche unter 128 MiB RAM vs. In-Memory-HNSW / RAM-Prefix-RaBitQ|Auftrag (Red-Team) vs. bestehendes `contextra-vector` (HNSW/ACORN)|**Physikalisch unvereinbar mit In-Memory-HNSW oder RAM-Prefix-Indizes:** Allein HNSW-Graphkanten (M = 16) für 10 Mio. Knoten belegen ~1,28 GB RAM; selbst Split-RaBitQ (D_m = D/2) benötigt 343,3 MiB (384-d) bzw. 572,2 MiB (768-d). Auflösung: Disk-basiertes IVF-RaBitQ-LIRE mit ausschließlich SQ8-Grobzentroiden im RAM (12,12 MiB für 768-d).|
|W-04|„Nachweisbare Sofortlöschung durch Kryptolöschung“ vs. EU-Aufsichtspraxis (DSGVO Art. 17 / EDPB 02/2025) und NIST SP 800-88 Rev. 2|Auftrag / Dok. 05 vs. EDPB Juli 2026 & NIST Sept. 2025|Reine Kryptolöschung bei unbegrenzter Chiffretext-Retention ist rechtlich angreifbar: Die EDPB-Leitlinien 02/2025 (v2, Juli 2026, für unveränderliche Ledger/Blockchains) stellen klar, dass verschlüsselte Daten personenbezogene Daten bleiben und Schlüsselvernichtung an vier strikte Vorbehalte geknüpft ist. Auflösung: Zweistufige Hybrid-Löschung (sofortiger KEK-Ratchet + fristgebundene physische FADE-Bereinigung).|
|W-05|„Keine Panics im Store“ vs. PostgreSQL-/Fjall-Praxis „bei `fsync`-Fehler Prozess abstürzen lassen“|MUSS (Auftrag) vs. Linux-`errseq_t`-Semantik|Unter Linux (ext4/XFS) markiert ein gescheiterter Writeback Pages als _clean_, sodass ein `fsync`-Retry fälschlich Erfolg meldet. Ein Panic verletzt das MUSS. Auflösung: Konstruktives **Fail-Closed Fencing** (`StoreState::PoisonedReadOnly`), Schließen aller Schreib-FDs und Fehlerrückgabe ohne Panic.|
|W-06|Ergebnisoffene Prüfung bestehender Rust-Engines vs. „Determinismus über Ports“ und „kein `unsafe`“|Auftrag vs. MUSS|Reife Rust-Engines (`fjall 3.1`, `SurrealKV 1.0`, `Turso`) koppeln direkt an `std::fs` oder `io_uring` und verhindern deterministische Fehlerinjektion über `contextra-ports`. Nur ein Eigenbau (oder ein tiefgreifender Fork, der den Wartungsvorteil zerstört) erfüllt das Port-MUSS.|
|W-07|Jetson-Orin/Thor-Unified-Memory vs. klassische Page-Cache-Nutzung / `mmap`|Zielhardware vs. LMDB-/Tidehunter-Muster|Auf Jetson UMA (Orin & Thor) konkurriert der Linux Page Cache direkt mit GPU-VLM-Gewichten und KV-Cache; reale 2025/2026-Fehlerberichte zeigen Blockaden bis `vm.drop_caches=3` und OOM/Thermal-Hänger. Auflösung: Verbot von `mmap`, strikt begrenzter Userspace-Block-Cache (36 MiB) und `posix_fadvise(POSIX_FADV_DONTNEED)` nach Scan-/Compaction-Strömen.|

### Expliziter Annahmen- und Verifikationskatalog

Alle fehlenden projektspezifischen Detailvorgaben aus den Dateien 01–10 werden als explizite Annahmen `[A]` formuliert und in Phase 0 unmittelbar gegen die Originaldokumente und das Repository geprüft:

  

|**Annahme-ID**|**Ausdrückliche Annahme `[A]`**|**Bestätigungs- oder Widerlegungsprüfung im Repository / Dok. 01–10**|
|---|---|---|
|A-01|Bestehender `contextra-store` schreibt Payloads über `MFW5`-WAL und wiederholt über `CSG2`-Compaction-Stufen um (AppWA >10×).|Code-Prüfung in `crates/contextra-store` (Flush-/Compaction-Pfad) sowie Abgleich mit gemessener WA in Dok. 03, 04 und 07.|
|A-02|`RC-1` bis `RC-12` (Dok. 06) erfassen die zwölf kanonischen Wurzelursachen: fehlender Verzeichnis-`fsync`, unsicheres `fsync`-Retry, gesplitteter Crash-Root (Store vs. Indizes), fehlende End-to-End-Prüfsummen/Torn-Write-Erkennung, `ENOSPC`-Korruption/Deadlock, Wanduhr-Abhängigkeit, unbegrenzte Tombstone-Latenz, Snapshot-Pinning gegen Löschung, unvollständige Ableitungslöschung, Schlüssel-Reuse/FTL-Reste, RAM-Spitzen bei Compaction/Vektorsuche sowie Write-Stall-Latenzschwänze.|Eins-zu-eins-Abgleich mit Datei 06; Umhängung der Rückverfolgbarkeitstabelle in Teil 12 auf die exakten RC-Nummern.|
|A-03|`P-01` bis `P-15` (Dok. 08) decken die im Auftrag gewichteten Physical-AI-/LLM-Probleme ab: Bitemporalität, Provenienz, Konsolidierung, Gedächtnisvergiftung, Embedding-Modellwechsel, multimodale/größere Nutzdaten, Epochen-Vergessen, Unified-Memory-Konkurrenz, Flash-Wear-Budget, Anytime-Deadline-Suche, Offline-Autonomie, 10-Mio.-Skalierung, Multi-Scope-Isolation, Schema-Evolution und deterministische Reproduzierbarkeit.|Abgleich gegen Datei 08; Nachjustierung der Gewichtungsfaktoren in Teil 3 gemäß Datei 08 und 10.|
|A-04|Ziel-Latenzbudgets `[V-10]` (außerhalb des Regelkreises): Group-Commit p99 ≤10 ms (NVMe/UFS) bzw. ≤25 ms (eMMC), Point-Get p99 ≤1 ms (Cache-Hit) / ≤5 ms (NVMe-Miss), Hybrid-Retrieval (Top-10 bei 10 Mio. Sätzen) p95 ≤20 ms (NVMe/UFS) bzw. ≤60 ms (eMMC).|Abgleich gegen Datei 10 (Budgets) + Messung via `benchmarks/contextra-bench` auf Jetson Orin/Thor und Cortex-A eMMC.|
|A-05|Codeumfang-Ziel für Wartbarkeit durch eine Einzelperson mit KI-Agenten: ≤15.000 LoC für `contextra-store` (ohne Test-Harness/Simulatoren) und ≤1.000 LoC für `contextra-sys`.|Abgleich gegen Datei 02 & 10 sowie Ist-Messung (`tokei crates/contextra-store crates/contextra-sys`).|

---

## Teil 2: Workload-Charakterisierung, Mengengerüst und Physik-Nachrechnung

Klassische OLTP-Benchmarks (wie YCSB) verfehlen die Realität eines langfristigen Roboter- und Agenten-Gedächtnisses systematisch, da sie weder zeitliche Epochen-Lokalität noch hohe Anteile abgeleiteter Strukturen (Embeddings, Volltext-Postings, konsolidierte Fakten) oder verbindliche Löschkaskaden abbilden. Gleichzeitig erzwingen Zielhardware und Flash-Physik harte Obergrenzen für Schreibverstärkung, RAM-Footprint und Zufalls-IOPS.

  

### Zielhardware-Profil (Stand Dezember 2026)

|**Plattform / Speicherklasse**|**Kern-Spezifikation (belegt)**|**Kritische Speicher-Engpässe und Entwurfskonsequenz**|
|---|---|---|
|**NVIDIA Jetson AGX Orin 64 GB / Orin NX 8–16 GB**|64 GB 256-bit LPDDR5 (204,8 GB/s, 15–60 W) bzw. 8–16 GB (102,4 GB/s)|Unified Memory (CPU + GPU + Page Cache geteilt); Page-Cache-Wachstum verdrängt VLM/VLA-Modelle → `advise(DONTNEED)` & kein `mmap`.|
|**NVIDIA Jetson AGX Thor (T5000)**|128 GB 256-bit LPDDR5X (273 GB/s, 40–130 W), Blackwell GPU, Arm Neoverse-V3AE, L4T R38.4 / Kernel 6.8.12-tegra|Reale 2025/2026-Fehler zeigen 53–55 GB blockierten `buff/cache` bis `vm.drop_caches=3` und Thermal-kworker-D-State-Hänger; Kernel 6.8.12 hat noch kein ext4/XFS-`RWF_ATOMIC` (ab 6.13).|
|**Cortex-A Industrial MPUs (i.MX 8M, AM62x, RK3568, RPi CM4/5) + eMMC 5.1**|HS400 8-Bit parallel, **halb-duplex**, Single-Command-Queue, 200–330 MB/s seq., **500–2.000 Random-Write-IOPS**, 8k–15k Random-Read-IOPS|Zufällige 4-KiB-Writes kollabieren auf einstellige MB/s; 32-GB-eMMC hat ~~32 TBW (~~1.000 P/E). Zwingt zu rein sequenziellen 16-MiB-Segmenten und kontiguierlichen Cluster-Reads.|
|**Embedded UFS 3.1**|2-Lane seriell **voll-duplex**, Queue Depth bis 32, 1,2–2,1 GB/s seq., 20k–60k Random-IOPS, aber +20–40 % aktive Leistung & steilere thermische Drosselung|Hervorragend für parallele Split-I/O-Vektorabfragen (<3,5 ms); thermische Drosselung verlangt Ratenbegrenzung der Hintergrund-Compaction.|
|**Consumer NVMe (M.2, ohne PLP) vs. Enterprise NVMe (mit PLP)**|Consumer: `FLUSH` ~1–4 ms (Rechnung: 1,8 ms), keine Stützkondensatoren; Enterprise: PLP-Kondensatoren machen DRAM-Cache nicht-flüchtig (`FLUSH` ~0,12 ms)|Consumer-NVMe ist der realistische Robotik-Regelfall: Einzel-`fsync` begrenzt Durchsatz auf ~556 Commits/s → Group Commit zwingend.|
|**NVMe ZNS vs. Flexible Data Placement (FDP, TP 4146)**|ZNS stagniert außerhalb von Hyperscalern; FDP reduziert RocksDB-WAF von ~3 auf ~1 mit 13 Zeilen Linux-Write-Hints und senkt DLWA in FDP-Rocks (2026) um bis zu 43 %, ist auf Embedded-M.2/eMMC/UFS aber noch kaum verfügbar|**ZNS wird nicht empfohlen.** FDP wird **nicht vorausgesetzt**, aber das Segmentmodell trennt Lebensdauerklassen (Hot WAL/L0, Warm Epoch-VLog, Cold Indizes), sodass ein optionaler 10-Zeilen-`WriteLifetimeHint` in `contextra-sys` künftige FDP-Laufwerke sofort nutzt.|

### Korrigiertes Mengengerüst bei 10 Millionen Datensätzen

Ausgehend von gemischten Physical-AI- und RAG-Agenten-Workloads wird der 10-Mio.-Sätze-Korpus in drei primäre und zwei abgeleitete Datenklassen zerlegt (`[A / R]`, alle Eingangswerte explizit ausgewiesen):

  

|**Datenklasse**|**Anteil an 10 Mio. Sätzen**|**Nutzdaten (roh)**|**Metadaten (Key, Bitemporal, Provenienz, `ValuePtr`)**|**Speicherort in AEGIS-KV**|**Rohvolumen (10 Mio.)**|
|---|---|---|---|---|---|
|Episodische Beobachtungen / Sensor-Events (kompakte Zustände, Tool-Spuren)|60 % (6,0 Mio.)|384 B|128 B|Extern im Epoch-VLog (>256 B)|3,07 GB|
|Text-Chunks / RAG-Passagen (Dokumente, Handbücher, Dialoge)|30 % (3,0 Mio.)|1.024 B|128 B|Extern im Epoch-VLog (>256 B)|3,46 GB|
|Konsolidierte Fakten, Graph-Kanten, Entitäts-Notizen|10 % (1,0 Mio.)|192 B|128 B|**Inline im Key-LSM** (≤256 B)|0,32 GB|
|Abgeleitete Vektoren (Basis: 50 % = 5 Mio. × 768-d; Worst-Case 100 % = 10 Mio.)|50 % (5,0 Mio.)|496 B (1-Bit + 4-Bit RaBitQ)|im Cluster-Header|Disk-IVF-RaBitQ (`VEC2`)|2,48 GB (4,96 GB bei 10 Mio.)|
|Abgeleitete BM25-Postings (3 Mio. Chunks × Ø 80 Terme × 6 B)|30 % (3,0 Mio.)|480 B / Chunk|Term-Anker|Disk-BM25 (`FTS2`)|1,44 GB|
|**Gesamt (logische Live-Daten, Basis-Mix)**|**100 % (10,0 Mio.)**|**Ø 948,8 B**|**Ø 128,0 B**|**Summe: Ø 1.076,8 B/Satz**|**10,77 GB**|

Unkomprimierte FP32-Vektoren würden bei 10 Mio. × 768-d allein **30,72 GB** beanspruchen (15,36 GB bei 384-d). Mit 1-Bit+4-Bit-RaBitQ schrumpft das reine Vektorvolumen für 10 Mio. × 768-d auf **4,00–4,96 GB** (2,08 GB bei 384-d), im Einklang mit dem RaBitQ-SSD-Preprint (Oktober 2026), das für Wiki-10M (10 Mio. × 768-d) **8,2 GB** inkl. 4-KB-Padding und Cluster-Strukturen misst (4,0–7,0× kleiner als DiskANN). Mit geschätzter LZ4-Kompression (~0,7× auf Text/JSON vor AEAD-Verschlüsselung) und Steady-State-Space-Amplification (1,20× im Mittel, 1,39× Spitze vor GC) liegt der **Gesamt-Plattenbedarf bei 10 Mio. Sätzen bei 10,41 GB (komprimiert) bis 15,00 GB (unkomprimierte Spitze)**.

  

### Physikalische Nachrechnung: Flash-Lebensdauer und Write Amplification

Im Preprint von Chen (Juni 2026) wird für verkörperte Roboterflotten eine gesamte Schreiblast von **24,4 TB/Roboter/Jahr** über einen **3–5-jährigen** Einsatzhorizont gemessen, wobei 128-GB-Premium-TLC (~128 TBW) ca. 5,25 Jahre durchhält, 128-GB-QLC jedoch bereits nach 1,75 Jahren und 32-GB-eMMC nach 0,26 Jahren ausfällt. Während hochfrequente Rohsensor-Ringpuffer nicht in das transaktionale Langzeitgedächtnis gehören, erzeugen bereits **200 Sätze/s × 1,5 KiB** anhaltender episodischer Speicherung **9,69 TB/Jahr** logische Schreiblast (moderater LLM-Agent mit 50 Sätzen/s × 1,5 KiB: **2,42 TB/Jahr**). Die theoretische Medien-Lebensdauer bis zur TBW-Grenze ergibt sich zu:

  

$$\text{Lebensdauer (Jahre)} = \frac{\text{TBW}_{\text{Medium}}}{\text{Logische Schreibrate} \times \text{AppWA} \times \text{FTL\_WA}}$$

Bei 9,69 TB/Jahr und modellierten FTL-Schreibverstärkungen (1,3–1,5× für sequenzielle 16-MiB-Segmente gegenüber 2,2× für zufällige 4-KiB-CoW-Seiten-Updates) unterscheidet unsere Nachrechnung zwischen dem **reinen KV-Kern** (`AEGIS-KV`: AppWA 2,3× × FTL_WA 1,3× = **3,0×** effektive NAND-WA) und dem **Gesamtsystem inklusive abgeleiteter Vektor- und BM25-Indizes** (AppWA 2,92× im Epochen-Robotik-Mix bzw. 3,27× bei 50-%-Zufallslöschung → **3,80–4,25×** effektive NAND-WA). Selbst unter Einrechnung sämtlicher Index-Schreibvorgänge (3,80×) erreicht eine 128-GB-Premium-TLC-NVMe (128 TBW) noch **3,48 Jahre** (ohne Indizes 4,42 Jahre) und eine 512-GB-Consumer-TLC-NVMe (300 TBW) **8,15 Jahre** (ohne Indizes 10,35 Jahre), während CoW-B+Bäume und klassische LSM-Trees binnen Monaten ausfallen.

  

Aus dieser Physik folgen zwei verbindliche Auslegungsgrenzen. Erstens sind 32-GB-Commodity-eMMC und 64-GB-QLC für 9,69 TB/Jahr prinzipiell unterdimensioniert: Auf eMMC-Robotern muss die Langzeit-Schreibrate durch vorgeschaltete Salience-/Admission-Filterung auf ≤2 TB/Jahr begrenzt (Lebensdauer bei 3,8× effektiver WA dann ~~4,2 Jahre auf 32 GB eMMC) oder industrielles pSLC-/3.000-P/E-eMMC (≥128 GB) vorgeschrieben werden. Zweitens deckelt die reine~~ ~~`FLUSH`~~~~-Latenz ohne PLP den ungebündelten Commit-Durchsatz physikalisch auf **~~250 Commits/s auf eMMC 5.1** (~~4 ms) bzw. **~~556 Commits/s auf Consumer-NVMe** (~1,8 ms). Erst **Single-Flusher Group Commit** (mehrere Transaktionen je 4-KiB-aligned Append und ein `fdatasync`) überwindet diese Schranke ohne Dauerhaftigkeitsverlust.

  

---

## Teil 3: Architekturalternativen, bestehende Engines und Bewertungsmatrix

### Fehleranalyse reifer und Rust-nativer Speicher-Engines

Eine ergebnisoffene Prüfung bestehender Engines anhand realer Fehlerberichte, Quellcode-Audits und begutachteter Arbeiten zeigt, warum selbst ausgereifte Systeme zentrale Anforderungen von `contextra-store` verfehlen.

  

**SQLite, LMDB und RocksDB (C/C++):** Alle drei scheiden primär durch das harte Rust- und No-`unsafe`-MUSS aus, liefern aber entscheidende Negativ-Lektionen. SQLite aktiviert Seiten-Prüfsummen nicht standardmäßig (`cksumvfs` ist eine optionale Erweiterung, die noch im August 2025 einen WAL-Recovery-Bug behob), unterliegt dem POSIX-`fcntl`-Lock-Abbruch bei beliebigem `close()` im Prozess und enthielt von Version 3.7.0 bis 3.51.2 (behoben März 2026) eine 16 Jahre unentdeckte WAL-Checkpoint-Race-Condition. LMDB besitzt keine Seiten-Prüfsummen und setzt den Prozess über `mmap` sofortiger Dateikorruption durch Wild-Pointer oder `SIGBUS` aus. RocksDB dokumentiert reale Crash-Fehler wie den unsynchronisierten `CURRENT`-Switch (`SetCurrentFile`, Dong et al. 2021), ungetrackte WAL-Löschungen zwischen parallelen Flush-Threads, doppelte `MANIFEST`-Schreibvorgänge in `DB::Open()` vor abgeschlossener Recovery sowie unbegrenzte Tombstone-Akkumulation unter langlebigen Snapshots.

  

**Rust-native Embedded-Kandidaten (Stand Dezember 2026):** **Turso** (vormals Limbo, Rust-Neuimplementierung von SQLite) demonstriert erfolgreich Deterministische Simulation (DST) in Rust, wird von den Maintainern 2026 jedoch ausdrücklich noch als Beta / nicht produktionsreif eingestuft (23–25 einzigartige Bugs durch DIRT 2026) und basiert auf B-Bäumen mit hoher Flash-WA. **SurrealKV 1.0** (Oktober 2026) liefert mit seinem Commit-Ring, Single-Flusher Group Commit und Segment-Poisoning nach gescheitertem WAL-`fsync` starke Designmuster (wobei die veröffentlichten Durchsatz-Faktoren aus dem eigenen Hersteller-Whitepaper stammen und hier nicht als unabhängige Belege gewertet werden); es fehlen jedoch Port-Deterministik, FADE-Löschfristen, native Kryptolöschung sowie serielle Isolation (Standard-Memtable zudem 100 MiB).

  

Auf Basis dieser Analyse werden **vier strukturell verschiedene Architekturen** gegeneinander bewertet:

  

- **Architektur A (****`fjall 3.1.13`** **Adapter + Krypto-/Index-Wrapper):** Pure Safe Rust (`#![forbid(unsafe_code)]`, MIT/Apache-2.0, MSRV 1.91), v3.0 mit Block-/Blob-Checksums, partitionierten Filtern und Compaction-integrierter KV-Separation. **Ausschlussgründe:** (1) Direkte Kopplung an `std::fs` und einen internen Threadpool macht **Determinismus über Ports** unmöglich. (2) Die dokumentierte Fehlerphilosophie empfiehlt Prozessabsturz bei I/O-Fehlern, im direkten Widerspruch zum No-Panic-/Fail-Closed-MUSS. (3) Noch Ende 2026 mussten kritische Crash-Lücken geschlossen werden (`lsm-tree` PR #337: fehlender `fsync` auf dem Blobs-Verzeichnis; Issue #329 zur Journal-Sync-Reihenfolge). (4) Keine FADE-Fristen, getrennte Crash-Wurzeln zwischen `fjall` und abgeleiteten Indizes sowie Ein-Maintainer-Risiko.
    
- **Architektur B (****`redb`** **2.6.x / 5.x-Linie 2026 CoW-B+Baum):** Pure Rust ohne `mmap` (seit Entfernen von `mmap` frei von `unsafe`), ACID, MVCC und `StorageBackend`-Trait. **Ausschlussgründe:** (1) Unverträgliche Flash-Schreibverstärkung (~44× effektive NAND-WA → Zerstörung von 128-GB-TLC in 0,30 Jahren). (2) Langlebige Leser pinnen gesamte CoW-Generationen. (3) Issue-Tracker-Problemberichte zu Power-Outage-Korruption (`redb#751`) und Off-by-one-Commit-Workaround in Produktivnutzung (`ord#3856`). (4) Keine FADE-Garantie, keine native Kryptolöschung, keine integrierten Vektor-/BM25-Indizes.
    
- **Architektur C (Clean-Room Leveled LSM ohne KV-Separation):** Erfüllt alle Rust- und Port-MUSS-Grenzen, verursacht aber modellierte ~21× effektive NAND-WA (Ausfall 128-GB-TLC nach 0,63 Jahren) und klassische, durch gekoppelte Flush-/Compaction-Stufen ausgelöste Write Stalls (DiaLSM 2026, Yu et al. FAST 2023).
    
- **Architektur D (GEWÄHLT – AEGIS-KV: Unified Sealed-WAL-as-VLog + Epoch Key-LSM + Native Derived Indexes):** Übernimmt das Prinzip aus **Tidehunter** (VLDB 2026), den WAL selbst als unveränderliches Value-Log mit ~1× Payload-WA zu nutzen, beseitigt aber Tidehunters 1,4–4× Klein-Record-Schwäche (bei 30–90 B) und dessen `mmap`-`unsafe` durch **selektive Inline-Speicherung ≤256 B** im 4-stufigen Key-LSM und reines POSIX-`pread`/`pwrite`. Epochen-Segmentierung erlaubt O(1)-Zero-Rewrite-Drop abgelaufener Fenster (RocksDB-FIFO-Prinzip), ergänzt um **FADE** (Lethe, SIGMOD 2020), **Early Tombstone Pruning** (SalesforceDB, CIDR 2026), Single-Flusher Group Commit sowie native Disk-IVF-RaBitQ-LIRE- und BM25-Segmente unter **einem** atomaren Ping-Pong-Superblock.
    

### Bewertungsmatrix (`[A: exakte Gewichte aus Datei 10 fehlen; Gewichtung nach Auftrag / Datei 08]`)

Bewertungsskala: 0 = K.O. / verfehlt MUSS, 1 = ungenügend, 3 = mittel, 5 = sehr gut.

  

|**Kriterium**|**Gewicht `[A]`**|**Arch. A (`fjall 3.1`)**|**Arch. B (`redb` CoW-B+)**|**Arch. C (Clean LSM)**|**Arch. D (**AEGIS-KV**)**|
|---|---|---|---|---|---|
|MUSS: Kein `unsafe`, keine Panics, deterministische Ports|Gate|**FAIL** (kein Port-FS, Crash-on-IO)|BEDINGT (Port-Backend, kein FADE/Crypto)|PASS|**PASS**|
|Crash-Konsistenz & Korruptionserkennung (inkl. Indizes)|20 %|2 (Split-Root, PR #337)|3 (Single-Root, aber #751/#3856)|4|**5** (Single-Root + MAC + CRC32C)|
|Nachweisbare Löschung (Flash, FADE, abgeleitetes Wissen)|20 %|2 (kein FADE, kein Kaskaden-Root)|2 (CoW-Reste, kein FADE)|3 (FADE teuer auf Payloads)|**5** (KEK-Ratchet + FADE + Epoch-Drop)|
|Flash-Lebensdauer & Write Amplification (Physical AI)|15 %|4 (4,5× NAND-WA)|1 (44× NAND-WA)|2 (21× NAND-WA)|**5** (3,0–3,8× NAND-WA)|
|10 Mio. Sätze bei ≤128 MiB RAM & ARM64-Latenzschwänze|15 %|3 (externe Indizes unkoordiniert)|2 (CoW-Stalls, Bloat)|3 (Compaction-Stalls)|**5** (112 MiB Budget, Group Commit)|
|Agenten-Gedächtnis (Bitemporal, Provenienz, Vergiftung, Modellwechsel)|15 %|2 (nur Overlay)|2 (nur Overlay)|4|**5** (First-Class im Kernformat)|
|Wartbarkeit (1 Person + KI-Agenten, Codeumfang, Verifikation)|15 %|3 (kleiner Wrapper, Blackbox-Kern)|4|3|**4** (~12k LoC, DST + Quint + Kani)|
|**Gewichteter Gesamtwert (max. 5,00)**|**100 %**|**2,55 (Ausgeschieden: MUSS)**|**2,30 (Ausgeschieden: Flash/RAM)**|**3,25**|**4,85 (Gewählt)**|

### Bewahren vs. Ersetzen gegenüber dem heutigen Contextra-Stand

|**Komponente im bestehenden Workspace**|**Entscheidung**|**Begründung**|
|---|---|---|
|`contextra-ports` & OS-Insel `contextra-sys`|**ÜBERNEHMEN & ERWEITERN**|Hexagonaler Schnitt ermöglicht DST und kapselt POSIX-Syscalls sauber; Erweiterung um `fdatasync`, `fsync_dir`, `advise(DONTNEED)`, `KeyAnchorPort`.|
|`contextra-text` (deutscher Analyzer `ß`→`ss`, Umlaute, Komposita, BM25/WAND-Scorer)|**ÜBERNEHMEN (Logik) / ERSETZEN (Persistenz)**|Bewährte deutsche Morphologie und Block-Max-WAND-Logik bleiben erhalten; Ablage erfolgt künftig in `FTS2`-Segmenten unter dem AEGIS-KV-Manifest.|
|`contextra-ingest`, `contextra-mcp`, `contextra-cli`, Fassaden-Semantik (`verify_erased`, `doctor`, `CommitSeq`)|**ÜBERNEHMEN**|Stabile äußere Produktschnittstelle bleibt erhalten; `verify_erased` prüft künftig KEK-Epochen und physische Segmentbereinigung.|
|`contextra-store` (`MFW5`-WAL, `CSG2`-Segmente, bisherige Compaction/Recovery)|**VOLLSTÄNDIG ERSETZEN**|Vor 1.0 erlaubt; Ersatz durch `VLG2`, `KSM2`, `SBK2_A/B`, `MNF2` und `CTKV_A/B` beseitigt die strukturellen Fehlerklassen konstruktiv.|
|`contextra-vector` (In-Memory HNSW / ACORN als Primärindex)|**ERSETZEN (>100k Vektoren)**|HNSW sprengt das 128-MiB-Limit um >10× und verliert Recall unter Filtern/Löschungen. Ersatz durch Disk-IVF-RaBitQ-LIRE (`VEC2`); exakter Flat-Scan bleibt für Kleinst-Epochen (<8k Vektoren) erhalten.|

### MUSS-Konformität und getrennte Bewertung optionaler Lockerungen

**AEGIS-KV erfüllt sämtliche MUSS-Anforderungen ohne jede Lockerung:** `#![forbid(unsafe_code)]` sowie Clippy-Verbot gegen `unwrap_used`, `expect_used`, `panic` und `indexing_slicing` in `contextra-store`, null Netzwerkcode, vollständige Port-Deterministik, Linux `x86_64` und `aarch64`, strikt außerhalb des Echtzeit-Regelkreises.

  

|**Optionale Lockerung (getrennt bewertet, nicht erforderlich)**|**Begründung & erwarteter Nutzen**|**Risiko & Eingrenzung**|**Alternative ohne Lockerung (Standard-Pfad)**|
|---|---|---|---|
|L-01: Isoliertes `unsafe` für ARM64-NEON/x86-AVX2-Intrinsics ausschließlich in `contextra-simd` (niemals in `contextra-store`)|Beschleunigt 1-Bit-RaBitQ-Popcount und SQ8-Skalarprodukte auf Cortex-A78AE / Neoverse-V3AE deutlich (geschätzt 4–8× CPU-Gewinn `[A]`).|Kleine Audit-Fläche (~250 LoC reine Arithmetik), durch Kani + Proptest gegen Safe-Referenz verifizierbar.|Autovektorisierter Safe-Rust-Code über feste `[u64; 12]`/`[i8; 64]`-Blöcke (`u64::count_ones()`). Etwas höhere CPU-Zeit, alle Latenzziele bleiben erreichbar.|
|L-02: Optionales `O_DIRECT` + `RWF_ATOMIC` (Linux ≥6.13, ext4/XFS) als Feature-Flag ausschließlich in `contextra-sys`|Verhindert Page-Cache-Belegung auf Jetson noch strikter und nutzt NVMe-AWUPF-Atomarität für 4-KiB-Schreibvorgänge.|Erfordert 4-KiB-Puffer-Alignment und Kernel-Erkennung; auf Jetson L4T R38.4 (Kernel 6.8.12) ohnehin inaktiv.|Standard-POSIX `pread`/`pwrite` + `fdatasync` + `posix_fadvise(DONTNEED)` in `contextra-sys`; identische Korrektheit auf allen Linux-Kerneln ≥5.10.|

---

## Teil 4: Systemarchitektur, Architekturringe und Port-Grenzen

AEGIS-KV erzwingt eine strikt azyklische, nach innen gerichtete Ringarchitektur. In **Ring 0** definieren `contextra-types` (unveränderliche IDs, `CommitSeq`, `BitemporalStamp`, `ProvenanceEnvelope`) und `contextra-ports` (`StoragePort`, `ClockPort`, `RngPort`, `KeyAnchorPort`) alle stabilen Verträge frei von `unsafe` und OS-Abhängigkeiten. **Ring 1** (`contextra-crypto`) kapselt sämtliche kryptografischen Primitive (`XChaCha20-Poly1305`, `BLAKE3`, `HKDF-SHA256`, `Zeroizing`-Schlüsselcontainer, KEK-Ratchet).

  

In **Ring 2** implementiert `contextra-store` (`#![forbid(unsafe_code)]`, Panic-frei) sechs entkoppelte Kernmodule: die _Single-Flusher Commit Pipeline_, den _Active WAL / Epoch VLog Manager_, die _Key-LSM Engine_ (MemTable, `KSM2`, FADE-Scheduler), die _Atomic Manifest & Ping-Pong Superblock Engine_, den _Unified S3-FIFO Bounded Block Cache (36 MiB)_ sowie die _MVCC Snapshot & Lease Registry_. **Ring 3** beherbergt die abgeleiteten, vollständig diskbasierten Indizes `contextra-vector` (`VEC2`) und `contextra-text` (`FTS2`), deren Dateigenerationen atomar über das Manifest von Ring 2 versioniert werden. **Ring 4** (`contextra-engine`) orchestriert bitemporale Abfragen, Provenienz-Kaskaden, Vergiftungs-Quarantäne und Blue-Green-Modellmigrationen. Sämtliche OS-Zugriffe bleiben strikt auf die **isolierte OS-Insel** **`contextra-sys`** beschränkt, die in Verifikation und CI nahtlos durch den deterministischen Fehlerinjektions-Simulator `contextra-testkit::FaultSimFs` ausgetauscht wird.

  

---

## Teil 5: Byte-genaue Datenformate und Speicherlayout

Alle On-Disk-Formate sind strikt **Little-Endian**-kodiert (einzige Ausnahme: `!commit_seq` im lexikografischen LSM-Schlüssel als Big-Endian), mit eindeutigen Magischen Bytes, Versionsfeldern, `db_uuid`-Bindung (verhindert Datei-Vertauschung zwischen Datenbank-Instanzen), schnellem **CRC32C** (Castagnoli) zur Vorprüfung sowie kryptografischer Authentifizierung (**Poly1305-AEAD** oder **keyed BLAKE3-MAC**). Alle reservierten Bytes sind zwingend `0x00` und Teil der authentifizierten Daten (AAD).

  

### Verzeichnisstruktur (`data_dir`)

Das Datenverzeichnis nutzt ausschließlich eindeutige, durch Manifest-Generationen identifizierte Dateinamen: `LOCK` (exklusives `flock(2)`-Lock, nicht `fcntl`-POSIX-Advisory-Lock, um Lock-Verlust durch `close()` in anderen Threads konstruktiv auszuschließen), `SBK2_A.bin` und `SBK2_B.bin` (Ping-Pong-Superblöcke, je 4.096 B), `MNF2_<id>.log` (Manifest-Log), `CTKV_A.bin` und `CTKV_B.bin` (Ping-Pong-Schlüssel-Vaults), `RESERVE.pad` (64 MiB vorallokierte `ENOSPC`-Notfallreserve) sowie die Unterverzeichnisse `vlg/VLG2_<epoch>_<seg_id>.seg`, `ksm/KSM2_<level>_<run_id>.sst`, `vec/VEC2_<space8>_<part_id>.idx` und `fts/FTS2_<gen>_<seg_id>.idx`.

  

### Format 1: Ping-Pong Superblock (`SBK2_A.bin` / `SBK2_B.bin` – exakt 4.096 Bytes)

Slot A akzeptiert ausschließlich gerade `super_gen` (`0, 2, 4, …`), Slot B ausschließlich ungerade (`1, 3, 5, …`). Beim Öffnen gewinnt der Slot mit höherer gültiger `super_gen` nach positiver `header_crc32c`- **und** `sbk_mac`-Prüfung.

  

|**Offset**|**Länge**|**Feldname**|**Typ**|**Semantik & Invariante**|
|---|---|---|---|---|
|`0..8`|8 B|`magic`|`[u8; 8]`|`b"CTXSBK2\0"`|
|`8..10`|2 B|`format_version`|`u16`|`2`|
|`10..12`|2 B|`flags`|`u16`|Bit 0: AEAD aktiv; Bit 1: HW-Anti-Rollback aktiv; Bit 2: Quarantäne aktiv|
|`12..16`|4 B|`sector_size`|`u32`|`4096` (Physische Blockausrichtung)|
|`16..32`|16 B|`db_uuid`|`[u8; 16]`|Einmalige Datenbank-UUID (bei Initialisierung erzeugt)|
|`32..40`|8 B|`super_gen`|`u64`|Strikt monoton; Parität muss zum Slot (A = gerade, B = ungerade) passen|
|`40..48`|8 B|`committed_seq`|`u64`|Höchste dauerhaft im Manifest verankerte `CommitSeq`|
|`48..56`|8 B|`active_manifest_id`|`u64`|ID der aktiven `MNF2`-Datei|
|`56..64`|8 B|`active_manifest_len`|`u64`|Exakte verbindliche Bytelänge von `MNF2` (schneidet Torn-Tail ab)|
|`64..96`|32 B|`manifest_blake3`|`[u8; 32]`|BLAKE3-Digest über `MNF2[0..active_manifest_len]`|
|`96..104`|8 B|`active_wal_seg_id`|`u64`|Aktives WAL-Segment für Recovery-Replay ab Checkpoint|
|`104..112`|8 B|`wal_checkpoint_offset`|`u64`|4-KiB-ausgerichteter Offset, ab dem WAL-Frames nach Manifest-Stand liegen|
|`112..120`|8 B|`ctkv_gen`|`u64`|Aktive `CTKV`-Generation (Parität bestimmt `CTKV_A` vs. `CTKV_B`)|
|`120..128`|8 B|`kek_epoch`|`u64`|Aktive KEK-Ratchet-Epoche (gebunden an `KeyAnchorPort`)|
|`128..160`|32 B|`ctkv_blake3`|`[u8; 32]`|BLAKE3-Digest der vollständigen aktiven `CTKV`-Datei|
|`160..168`|8 B|`anti_rollback_counter`|`u64`|Spiegel des externen HW-Zählers (TPM2 NV / eMMC RPMB), falls aktiviert|
|`168..176`|8 B|`min_live_seq`|`u64`|Niedrigste noch durch Compaction/Purge erhaltene `CommitSeq`|
|`176..208`|32 B|`embedding_space_root`|`[u8; 32]`|Merkle-Wurzel aller aktiven `EmbeddingSpaceManifest`-Einträge|
|`208..4060`|3.852 B|`reserved_zero`|`[u8; 3852]`|Zwingend `0x00`; füllt 4-KiB-Seite exakt aus|
|`4060..4064`|4 B|`header_crc32c`|`u32`|CRC32C über `0..4060` (trennt Bitfäule von falschem KEK)|
|`4064..4096`|32 B|`sbk_mac`|`[u8; 32]`|Keyed BLAKE3-MAC (`SBK_AuthKey = KDF(KEK_epoch, "sbk-mac")`) über `0..4064`|

### Format 2: Active WAL / Sealed Epoch VLog Segment (`VLG2` – exakt 16 MiB = 4.096 × 4.096 B)

Jedes neue `VLG2`-Segment wird vor der Nutzung vollständig mit 16 MiB Nullbytes beschrieben (nicht per `FALLOC_FL_ZERO_RANGE`, da ungeschriebene Extents auf ext4/XFS beim ersten Beschreiben doch wieder Extent-Metadaten-Updates auslösen) und einmalig mit `fsync(file) + fsync(vlg_dir)` persistiert. Alle anschließenden Commits schreiben auf fixe Block-Extents ohne `i_size`-Änderung, sodass **`fdatasync()`** Dateisystem-Metadaten-Journal-Commits einspart (typischerweise 2–3× höherer Durchsatz auf ext4 `data=ordered` gegenüber `fsync()`).

  

**Seite 0 (****`0..4096`****): Segment-Header (4.096 B)**

  

|**Offset**|**Länge**|**Feldname**|**Typ**|**Semantik**|
|---|---|---|---|---|
|`0..8`|8 B|`magic`|`[u8; 8]`|`b"CTXVLG2\0"`|
|`8..10`|2 B|`version`|`u16`|`2`|
|`10..12`|2 B|`flags`|`u16`|Bit 0: `SEALED`; Bit 1: `LZ4_ENABLED`; Bit 2: `UNTRUSTED_TIER`|
|`12..16`|4 B|`reserved`|`u32`|`0`|
|`16..32`|16 B|`db_uuid`|`[u8; 16]`|Datenbank-Bindung|
|`32..40`|8 B|`seg_id`|`u64`|Global eindeutige, monotone Segment-ID|
|`40..48`|8 B|`epoch_id`|`u64`|Zeit-/Retention-Epoche für O(1)-Zero-Rewrite-Drop|
|`48..64`|16 B|`key_scope_id`|`[u8; 16]`|Subjekt-/Tenant-Scope oder `0xFF…FF` (`MULTI_SCOPE_SENTINEL`)|
|`64..72`|8 B|`first_commit_seq`|`u64`|Erste `CommitSeq` im Segment|
|`72..80`|8 B|`last_commit_seq`|`u64`|`0` solange aktiv; beim Sealing gesetzt|
|`80..88`|8 B|`valid_frame_count`|`u64`|Anzahl geschriebener Frames (beim Sealing fixiert)|
|`88..96`|8 B|`max_delete_deadline_ms`|`u64`|Früheste FADE-Frist (monotone Zeit) enthaltener Tombstones|
|`96..4060`|3.964 B|`reserved_zero`|`[u8; 3964]`|`0x00`|
|`4060..4064`|4 B|`crc32c`|`u32`|CRC32C über `0..4060`|
|`4064..4096`|32 B|`hdr_mac`|`[u8; 32]`|Keyed BLAKE3-MAC über `0..4064`|

**Seiten 1..4095 (je exakt 4.096 Bytes): Atomare Commit-Frames**

  

|**Offset**|**Länge**|**Feldname**|**Typ**|**Semantik**|
|---|---|---|---|---|
|`0..4`|4 B|`frame_magic`|`u32`|`0x4652_4D32` (`"FRM2"`; `0x0000_0000` markiert unbeschriebenes Ende)|
|`4..6`|2 B|`frame_flags`|`u16`|Bit 0: `FIRST`, Bit 1: `CONT`, Bit 2: `LAST`, Bit 3: `LZ4`, Bit 4: `COMMIT_END`|
|`6..8`|2 B|`payload_len`|`u16`|Nutzdatenlänge (`1..=4008`)|
|`8..16`|8 B|`commit_seq`|`u64`|Zugehörige `CommitSeq` der Transaktion|
|`16..24`|8 B|`frame_idx`|`u64`|Strikter Seitenindex `1..=4095` (erkennt Reordering/Replay)|
|`24..40`|16 B|`dek_id`|`[u8; 16]`|Schlüssel-ID `(KeyScope, Epoch)` in `CTKV`|
|`40..64`|24 B|`xchacha_nonce`|`[u8; 24]`|Deterministisch: `BLAKE3_XOF(db_uuid \| seg_id \| frame_idx \| commit_seq)[0..24]`|
|`64..4072`|4.008 B|`ciphertext`|`[u8; 4008]`|`XChaCha20-Poly1305` (Klartext + Zero-Padding auf 4.008 B)|
|`4072..4088`|16 B|`poly1305_tag`|`[u8; 16]`|AEAD-Tag; AAD = `db_uuid \| seg_id \| frame_idx \| commit_seq \| dek_id \| frame_flags \| payload_len`|
|`4088..4092`|4 B|`frame_crc32c`|`u32`|CRC32C über `0..4088`|
|`4092..4096`|4 B|`tail_sentinel`|`u32`|`(frame_idx as u32) ^ 0xA55A_3C3C` (erkennt 512-B-Shorn-Writes)|

Die deterministische Ableitung der 192-Bit-Nonce aus dem global eindeutigen, niemals wiederverwendeten 4-Tupel `(db_uuid, seg_id, frame_idx, commit_seq)` schließt Nonce-Kollisionen selbst unter defektem OS-RNG oder deterministischer Simulation konstruktiv aus.

  

### Format 3: Key-LSM-Tabelle (`KSM2`), `ValuePtr` und Schlüsselordnung

Der interne LSM-Schlüssel lautet `[namespace: u8][scope_hash: 8 B][user_key: var][!commit_seq: u64 BE][entry_kind: u8]`. Durch bitweises Invertieren von `commit_seq` in Big-Endian liegen neuere Versionen lexikografisch vor älteren (O(1)-Seek auf den jüngsten gültigen Eintrag für jeden Snapshot). Der 16-Byte-`ValuePtr` kodiert `seg_id: u64` (8 B), `frame_idx: u16` (2 B), `span_frames: u16` (2 B), `inner_off: u16` (2 B) und `flags: u16` (2 B).

  

Jeder `KSM2`-Eintragswert (Klartext innerhalb 4-KiB-AEAD-Datenblöcken) beginnt mit einem festen **64-Byte-Metadaten-Header**: `valid_from_ms: i64` (`0..8`), `valid_until_ms: i64` (`8..16`), `superseded_seq: u64` (`16..24`), `provenance_flags: u32` (`24..28`: `trust_level`, `source_class`, `scope_ceiling_tag`, `quarantined`), `payload_len: u32` (`28..32`), `origin_hash: [u8; 16]` (`32..48`) und `dek_id: [u8; 16]` (`48..64`), unmittelbar gefolgt von entweder dem Inline-Payload (falls `payload_len ≤ 256`) oder dem 16-Byte-`ValuePtr` (falls `payload_len > 256`).

  

Die `KSM2`-Datei gliedert sich in:

  

1. **Header (64 B):** `magic ("CTXKSM2\0", 8 B)`, `version (2 B)`, `level (2 B)`, `flags (4 B)`, `db_uuid (16 B)`, `run_id (8 B)`, `min_seq (8 B)`, `max_seq (8 B)`, `reserved (4 B)`, `crc32c (4 B)`.
    
2. **Datenblöcke (****`N × 4.096 B`****):** Präfix-komprimierte KV-Einträge, jeder 4-KiB-Block individuell AEAD-verschlüsselt (`Poly1305` + `CRC32C` analog `VLG2`).
    
3. **Partitionierte Filterblöcke (****`M × 4.096 B`****):** Ribbon-Filter (~7 Bits/Key, rund ein Drittel weniger Speicher als klassische 10-Bit-Bloom-Filter bei vergleichbarer FPR) oder Bloom-Filter, on-demand im 36-MiB-Block-Cache gehalten.
    
4. **Zweistufige Indexblöcke (****`K × 4.096 B`****):** Top-Level-Fence-Keys + Partition-Offsets.
    
5. **FADE-/Meta-Block (4.096 B):** `oldest_tombstone_seq: u64`, `oldest_tombstone_mono_ms: u64`, `tombstone_count: u64`, `live_count: u64`, `referenced_dek_bloom: [u8; 256]` (2.048-Bit-Filter aller im Run referenzierten DEKs für gezieltes FADE-Targeting).
    
6. **Footer (exakt 128 B):** `data_off/len (16 B)`, `filter_off/len (16 B)`, `index_off/len (16 B)`, `meta_off/len (16 B)`, `entry_count (8 B)`, `reserved_zero (12 B)`, `magic ("KSM2END\0", 8 B)`, `crc32c (4 B)`, `footer_mac (32 B)` (Summe: 128 B).
    

### Format 4: Manifest-Log (`MNF2`) und Ciphertext Keyring Vault (`CTKV_A/B`)

Jeder **4-KiB-****`MNF2`****-Delta-Frame** besitzt exakt denselben Aufbau: `0..4` `magic (0x4D4E_4632)`, `4..8` `payload_len (u32)`, `8..16` `manifest_seq (u64)`, `16..48` `prev_frame_blake3 ([u8; 32])`, `48..4060` serialisierte typisierte Edits (`AddVlg`, `DropVlg`, `AddKsm`, `DropKsm`, `SetVecPartition`, `SetFtsSegment`, `SetKeyVaultGen`, `SetEmbeddingSpace`, `AdvanceMinSeq`) + Zero-Padding, `4060..4064` `crc32c`, `4064..4096` `frame_mac (keyed BLAKE3)`. Ab 4 MiB Dateigröße schreibt der Flusher atomar eine neue kompakte Basis-Generation `MNF2_<id+1>.log` und schaltet über `SBK2` um.

  

Der **Ping-Pong Keyring Vault (****`CTKV_A.bin`** **/** **`CTKV_B.bin`****)** besitzt einen festen **96-Byte-Header** (AAD): `0..8` `magic ("CTXKV2\0\0")`, `8..10` `version (2)`, `10..12` `flags`, `12..16` `entry_count (u32)`, `16..32` `db_uuid`, `32..40` `ctkv_gen (u64)`, `40..48` `kek_epoch (u64)`, `48..72` `xchacha_nonce ([u8; 24])`, `72..88` `reserved_zero`, `88..92` `header_crc32c`, `92..96` `entry_count_mirror (u32)`. Direkt dahinter folgt der `XChaCha20-Poly1305`-Chiffretext über `entry_count × 48 B` (`dek_id: [u8; 16]` + `dek_key: [u8; 32]`; widerrufene Schlüssel werden vollständig ausgelassen), abgeschlossen von `16 B Poly1305 Tag` und `32 B BLAKE3-Gesamtdigest` (gespiegelt in `SBK2.ctkv_blake3`).

  

### Format 5: Disk-Vektorpartition (`VEC2`) und Volltextsegment (`FTS2`)

Der **`VEC2`****-Header (exakt 128 Bytes)** umfasst: `0..8` `magic ("CTXVEC2\0")`, `8..10` `version (2)`, `10..12` `dim (u16)`, `12..14` `quant_mode (1 = 1b-RaBitQ + 4b-RotSQ, 2 = 1b-RaBitQ + 8b-RotSQ)`, `14..16` `flags`, `16..32` `db_uuid`, `32..64` `embedding_space_id ([u8; 32])`, `64..68` `cluster_count (u32)`, `68..76` `vector_count (u64)`, `76..84` `commit_seq (u64)`, `84..100` `dek_id ([u8; 16])`, `100..116` `rotation_seed ([u8; 16])`, `116..124` `reserved_zero`, `124..128` `crc32c`. Darauf folgen das Cluster-Offset-Verzeichnis und je Cluster ein kontiguierlicher Satz aus 4-KiB-AEAD-Seiten: zuerst `ClusterMeta` (64 B) + **Stage-1-Präfixseiten** (32er-FastScan-Batches aus transponierten 1-Bit-RaBitQ-Codes, 3 `f32`-Schrankenfaktoren, `doc_id: u64` und `filter_mask: u64` für Trust/Scope/Alive-Bits) und unmittelbar anschließend **Stage-2-Refine-Seiten** (4-Bit- oder 8-Bit-Rotational-SQ-Codes in identischer Slot-Reihenfolge).

  

Die **`FTS2`****-Segmente** speichern 4-KiB-AEAD-Blöcke mit delta- und bitgepackten `doc_id`-/`tf`-Postings in 128-Dokument-Subblöcken samt 1-Byte-quantisiertem `block_max_score` (Block-Max MaxScore) sowie einem präfixkomprimierten Term-Wörterbuch am Segmentende (im RAM liegen nur 1-von-64-Ankerblöcke = ~4 MiB).

  

---

## Teil 6: Protokolle, Dauerhaftigkeitsbarrieren und Abbruchsemantik

### Linux-Dauerhaftigkeitsregeln (ext4, XFS, FUA, `errseq_t`, `io_uring`)

Empirische Untersuchungen zu Dateisystem-Crash-Verhalten — ALICE (Pillai et al., OSDI 2014), CrashMonkey (Mohan et al., OSDI 2018: 26 Crash-Bugs in ext4, F2FS, Btrfs und sogar dem verifizierten FSCQ) und Rebello et al. (USENIX ATC 2020 / ACM TOS 2021) — erzwingen vier eiserne Betriebsregeln:

  

1. **Verzeichnis-Synchronisation nach** **`rename`** **und** **`create`****:** `rename()` ist nur im RAM-Namensraum atomar, nicht absturzsicher. Jede neue Datei folgt zwingend der Kette `write -> fsync(file) -> rename -> fsync(parent_dir)`.
    
2. **Kein** **`fsync`****-Retry nach** **`EIO`****:** Auf ext4 (`ordered` und `data` mode) und XFS markiert der Kernel gescheiterte Writeback-Pages als _clean_, belässt jedoch die **neuen, ungeschriebenen** Daten im Page Cache (`errseq_t` meldet den Fehler je offenem FD nur einmal). Ein wiederholtes `fsync()` liefert `Ok(0)`, obwohl die Daten nie auf Flash gelandet sind; in ext4 `data=journal` wird `EIO` zudem erst beim _zweiten_ `fsync` gemeldet, und ext4 remountet im Gegensatz zu XFS (Filesystem-Shutdown) nur optional read-only (`errors=remount-ro`). Daher versetzt jeder `fsync`/`fdatasync`-Fehler den Store unwiderruflich in `StoreState::PoisonedReadOnly`.
    
3. **Verzicht auf** **`io_uring`** **in v1:** Trotz hoher Leistung in async-Engines wie Turso oder PipeANN verlangt `io_uring` umfangreiches `unsafe` für kernel-geteilte DMA-Puffer (Use-after-Free bei Future-Drop), scheitert teils an kernelversionsabhängigen `RLIMIT_MEMLOCK`-Grenzen (LWN Oktober 2026) und weist 2026 weiterhin kritische Kernel-Sicherheitslücken auf (z. B. `CVE-2026-73849` in `io_uring zcrx`). `contextra-sys` nutzt daher ausschließlich POSIX `pread`/`pwrite`/`fdatasync`/`fsync` — vollständig kompatibel mit Kernel 6.8-tegra, Container-`seccomp` und `FaultSimFs`.
    
4. **Consumer-Medien ohne PLP:** Da Consumer-NVMe und eMMC volatile Schreibcaches ohne Stützkondensatoren nutzen und 14 von 17 getesteten Commodity-SSDs bei Zheng et al. (OSDI 2014 / TOCS 2016) unter Stromausfall Shorn-Writes, Bitfehler oder nicht-serialisierbare Schreibreihenfolgen zeigten, sichern `tail_sentinel`, `CRC32C` und `Poly1305` jeden einzelnen 4-KiB-Frame unabhängig von Hardware-Versprechen ab.
    

### Protokoll 1: Group-Commit-Schreibpfad und Zero-Rewrite WAL-Sealing

1. **Zulassung & Validierung (RAM):** Der Schreiber prüft `StoreState::Healthy`, validiert `EmbeddingSpaceId` sowie `stat_free_bytes() ≥ RESERVE_FLOOR` (32 MiB), holt ein Backpressure-Permit und reiht seinen `WriteBatch` in den Commit-Ring ein (analog SurrealKV). _Barriere:_ Keine. _Abbruchverhalten:_ Kein Effekt auf das Speichermedium; Zustand unverändert.
    
2. **Batch-Bündelung & AEAD-Kodierung (Single Flusher, RAM):** Der Flusher bündelt wartende Batches bis 256 KiB oder max. 2 ms (je nach `SyncPolicy`), vergibt strikt monotone `CommitSeq`, komprimiert Payloads >256 B per Safe-LZ4, verschlüsselt in 4-KiB-Frames (`XChaCha20-Poly1305` mit deterministischer Nonce) und markiert den letzten Frame mit `COMMIT_END`. _Barriere:_ Keine. _Abbruchverhalten:_ Kein Effekt auf das Speichermedium.
    
3. **Sequenzieller Append in vorallokiertes** **`VLG2`** **(****`pwrite_all`****):** Der Flusher schreibt alle 4-KiB-Frames ab `active_wal_offset` in das aktuelle `VLG2`-Segment. _Barriere:_ Keine. _Abbruchverhalten:_ Unvollständige oder umgeordnete Frames am Dateiende werden beim Neustart anhand von `frame_magic`, `frame_idx`, `tail_sentinel`, `CRC32C`, `Poly1305` oder fehlendem `COMMIT_END` sauber als Torn Tail verworfen.
    
4. **Dauerhaftigkeitsbarriere B1 (****`fdatasync(wal_fd)`****):** Erzwingt die Persistenz der geschriebenen Frames. Bei `Err(EIO)` schaltet der Store sofort auf `StoreState::PoisonedReadOnly`, schließt `wal_fd`, aktualisiert die MemTable **nicht** und liefert `StoreError::DurabilityFailure` an alle wartenden Schreiber. _Barriere:_ `fdatasync(wal_fd)`. _Abbruchverhalten:_ Erfolgt der Stromausfall nach Abschluss von B1 vor Schritt 5, spielt Recovery die vollständige `COMMIT_END`-Transaktion deterministisch wieder ein.
    
5. **In-Memory-Apply & Sichtbarkeitsfreigabe:** Der Flusher fügt Schlüssel, Bitemporal-/Provenienz-Header sowie Inline-Wert (≤256 B) bzw. `ValuePtr` (>256 B) in die aktive MemTable ein, hebt `visible_commit_seq` atomar (`Release`) an und bestätigt `Ok(CommitSeq)`. _Barriere:_ RAM-Synchronisation (Daten bereits durch B1 dauerhaft). _Abbruchverhalten:_ WAL-Suffix und MemTable stimmen überein; Recovery reproduziert denselben Zustand.
    
6. **Zero-Rewrite WAL-Sealing (bei 16 MiB oder Epochenwechsel):** Schritt 6a legt `VLG2_<seg+1>.seg` mit 16 MiB Nullbytes an + `fsync(next_wal_fd)` + `fsync(vlg_dir)` **(Barriere B2)**; Schritt 6b schreibt Seite 0 (`SEALED`, `last_commit_seq`, `valid_frame_count`) des vollen Segments + `fdatasync(old_wal_fd)` **(Barriere B3)**; Schritt 6c schreibt den neuen `KSM2`-L0-Run + `fsync(ksm_fd)` + `fsync(ksm_dir)` **(Barriere B4)**; Schritt 6d hängt `AddVlg`/`AddKsm`/`active_wal_seg_id` an `MNF2` an + `fdatasync(mnf_fd)` **(Barriere B5)**; Schritt 6e schreibt den inaktiven `SBK2`-Slot (`super_gen + 1`) + `fdatasync(sbk_fd)` **(Barriere B6)**. _Abbruchverhalten:_ Bei Abbruch nach 6a, 6b, 6c oder 6d bleibt der bisherige `SBK2` aktiv; Recovery löscht unreferenzierte Waisen-Dateien (`next_wal`, `ksm`) und spielt das alte WAL ab Checkpoint vollständig ein. Bei Abbruch nach 6e ist der neue `SBK2` aktiv und das alte WAL dient ohne ein einziges Payload-Umschreiben direkt als unveränderliches `VLG2`-Segment.
    

### Protokoll 2: Deterministische Crash-Recovery und Korruptionsprüfung

1. **Exklusives Lock:** `acquire_exclusive_lock("LOCK")` via `flock(2)`. _Barriere:_ OS-Lock. _Abbruchverhalten:_ Kein Schreibzugriff.
    
2. **Superblock-Auswahl & Anti-Rollback:** Beide `SBK2_A/B`-Dateien lesen, `magic`, `db_uuid`, `super_gen`-Parität, `header_crc32c` und `sbk_mac` prüfen. Ist `KeyAnchorPort::read_anti_rollback_counter()` verfügbar und `sbk.anti_rollback_counter < hw_counter`, bricht `open()` hart mit `StoreError::RollbackDetected` ab. Bei gescheitertem `sbk_mac` trotz gültigem `header_crc32c` erfolgt die präzise Meldung eines Schlüssel-Mismatches. _Barriere:_ Keine (reiner Lesevorgang). _Abbruchverhalten:_ Idempotent wiederholbar.
    
3. **Abschluss unterbrochener KEK-Ratchets:** Liegt `KeyAnchorPort` genau eine Epoche hinter `sbk.kek_epoch` (Crash zwischen `SBK2`-Switch und `commit_ratchet`), leitet Recovery `KEK_{e+1}` deterministisch einmalig ab und schließt `commit_ratchet(e+1, counter)` ab **(Barriere B1)**. _Abbruchverhalten:_ Idempotent wiederholbar, solange `KeyAnchorPort` noch nicht umgeschaltet hat.
    
4. **Vault- und Manifest-Verifikation:** Aktives `CTKV` laden, gegen `sbk.ctkv_blake3` und `Poly1305` prüfen; `MNF2[0..active_manifest_len]` laden, `manifest_blake3` und interne Frame-Hash-Kette verifizieren; Existenz und Footer-MAC aller referenzierten `VLG2`/`KSM2`/`VEC2`/`FTS2`-Dateien prüfen. _Barriere:_ Keine. _Abbruchverhalten:_ Bei jeder Abweichung harter Abbruch (`BitrotDetected`), niemals stilles Überspringen.
    
5. **WAL-Suffix-Replay:** `active_wal_seg_id` ab `wal_checkpoint_offset` sequenziell prüfen. Vollständige Transaktionen (`COMMIT_END`) werden in die aktive MemTable eingespielt. Ein unvollständiger Tail am Dateiende wird durch Nullung + `fdatasync(wal_fd)` **(Barriere B2)** bereinigt; ein fehlerhafter Frame **vor** einem gültigen Folge-`COMMIT_END` führt sofort zum harten Abbruch `StoreError::BitrotDetected`. _Abbruchverhalten:_ Vor B2 idempotent wiederholbar; nach B2 sauberer Append-Punkt garantiert.
    
6. **Waisen-Bereinigung:** Alle nicht im verifizierten Manifest referenzierten Dateien in `vlg/`, `ksm/`, `vec/`, `fts/` per `unlink()` entfernen + `fsync_dir` auf jedes modifizierte Unterverzeichnis **(Barriere B3)**. _Abbruchverhalten:_ Idempotent bei erneutem Start.
    

### Protokoll 3: Zweistufige Hybrid-Löschung und KEK-Ratchet

1. **Provenienz-Kaskadenauflösung (RAM/KSM2):** Ermittlung aller Primär-Records, abgeleiteten Chunks, Vektor-IDs, BM25-Dokument-IDs und konsolidierten Fakten über den Provenienz-Rückwärtsindex. Mehrfach-Quellen-Konsolidierungen werden als `NeedsReconsolidation` markiert und sofort ausgeblendet. _Barriere:_ Keine. _Abbruchverhalten:_ Kein Effekt.
    
2. **Stufe 1a – KEK-Staging & neues** **`CTKV`** **(bei Scope-/Epochen-Löschung oder periodischer Rotation):** Widerrufene `dek_id`s werden im RAM entfernt, `KEK_{e+1} = BLAKE3_KDF(KEK_e, "ctx-kek-ratchet" |
    

| (e+1))`berechnet und via`KeyAnchorPort::stage_next_kek(e+1, KEK_{e+1})`gestaged **(Barriere B1)**. Anschließend wird der inaktive`CTKV`-Slot (`ctkv_gen + 1`, ohne gelöschte DEKs, verschlüsselt unter` KEK_{e+1}`) geschrieben +` fsync(ctkv_new)`**(Barriere B2)**. *Abbruchverhalten:*`SBK2`zeigt noch auf`e`; alter KEK ist unversehrt; Löschung wird idempotent wiederholt. 3. **Stufe 1b – Tombstone-WAL, Manifest &` SBK2`-Umschaltung:** Tombstone-Batch (mit` fade_deadline_mono_ms = now_mono + policy.max_physical_delay`) ins WAL schreiben +` fdatasync(wal_fd)`**(Barriere B3)**;`MNF2`-Edit (`SetKeyVaultGen`,` RevokeDekIds`) +` fdatasync(mnf_fd)`**(Barriere B4)**; neuen`SBK2`-Slot (`ctkv_gen + 1`,` kek_epoch = e + 1`,` anti_rollback_counter + 1`) schreiben +` fdatasync(sbk_fd)`**(Barriere B5)**. *Abbruchverhalten:* Vor B5 gilt alter Stand; ab B5 ist die Löschung dauerhaft committed. 4. **Stufe 1c – Irreversible Anker-Fortschaltung:**`KeyAnchorPort::commit_ratchet(e+1, new_counter)`löscht/überschreibt`KEK_e`im Root-Anker dauerhaft, inkrementiert den HW-Monoton-Zähler und zeroized`KEK_e`im RAM **(Barriere B6)**. Danach wird`ErasureReceipt { stage: CryptoErased }`ausgegeben. *Abbruchverhalten:* Bei Stromausfall zwischen B5 und B6 vollendet Recovery Schritt 3 den Ratchet automatisch vor Freigabe des Stores. 5. **Stufe 2a – O(1) Whole-Segment-Drop:** Vollständig widerrufene`VLG2`/`VEC2`/`FTS2`-Segmente (ohne aktives Snapshot-Lease) werden in` MNF2`+`SBK2`ausgetragen **(Barriere B7)**, danach per`unlink()`entfernt +`fsync_dir`**(Barriere B8)**. *Abbruchverhalten:* Vor B7 bleiben Segmente referenziert (aber kryptografisch unlesbar); zwischen B7 und B8 löscht Recovery sie als Waisen. 6. **Stufe 2b – Fristgebundener FADE-Rewrite gemischter Segmente:** Sobald`now_mono ≥ oldest_tombstone_mono_ms + level_ttl`, kopiert der Compaction-Job ausschließlich lebende Einträge unter gültigen DEKs in neue Segmente +` fsync(new_files)`+`fsync_dir`**(Barriere B9)**, schaltet`MNF2`+`SBK2`atomar um **(Barriere B10)** und löscht Altdateien +`fsync_dir`**(Barriere B11)**. Anschließend Hochstufung auf`ErasureStage::PhysicallyPurged`. _Abbruchverhalten:_ Identisch zu Protokoll 4; niemals Datenverlust für unbetroffene Sätze.

  

### Protokoll 4: Compaction & VLog-GC unter Rate-Limiting und MVCC-Leases

1. **Kandidaten- und Watermark-Auswahl (RAM):** Berechnung von `gc_watermark = min(active_snapshot_seqs)` aus der 64-fach geshardeten Snapshot-Registry (analog SurrealKV); Abgelaufene Leases (>30 s) werden entzogen. Auswahl priorisiert (a) überschrittene FADE-Fristen, (b) L0 > 4 Runs oder Level-Faktor >8×, (c) VLog-Live-Anteil <50 %. _Barriere:_ Keine. _Abbruchverhalten:_ Kein Disk-Effekt.
    
2. **Ratenbegrenztes Streaming-Rewrite:** Maximal 1 gleichzeitiger Job, fester 8-MiB-Puffer, I/O-Drossel (25 % Medienbandbreite), `AdviseHint::DontNeed` nach jedem 1-MiB-Leseblock (schützt Jetson UMA), Early Tombstone Pruning (CIDR 2026) bei bekannten Erstversionen. Abschließend `fsync(new_files)` + `fsync_dir` **(Barriere B1)**. _Abbruchverhalten:_ Neue Dateien sind unreferenziert und werden beim Neustart sicher gelöscht.
    
3. **Atomarer Manifest- und Superblock-Einbau:** Prüfung gegen zwischenzeitlich widerrufene DEKs (siehe Red-Teaming #6), Append in `MNF2` + `fdatasync(mnf_fd)` **(Barriere B2)**, `SBK2`-Switch + `fdatasync(sbk_fd)` **(Barriere B3)**. _Abbruchverhalten:_ Vor B3 bleibt alter Zustand intakt; ab B3 sind neue Runs aktiv.
    
4. **Verzögerte Dateilöschung:** Sobald kein aktives Snapshot-Lease die Altdateien mehr referenziert, erfolgen `unlink()` + `fsync_dir` **(Barriere B4)**. _Abbruchverhalten:_ Bei Crash vor B4 räumt Recovery Altdateien als Waisen auf.
    

### Protokoll 5: Blue-Green Embedding-Modellwechsel

1. **Space-Registrierung:** Berechnung von `EmbeddingSpaceId = BLAKE3(canonical_manifest)` und Persistenz in `MNF2` + `SBK2` **(Barriere B1)** samt Aktivierung von Dual-Write (`space_old` aktiv, `space_new` Schattenaufbau). _Abbruchverhalten:_ Vor B1 keine Änderung; nach B1 startet Dual-Write konsistent.
    
2. **Wiederaufsetzbarer Backfill:** Hintergrund-Task liest Original-Payloads aus `VLG2` nach aufsteigender `CommitSeq` in 1.000er-Batches, schreibt quantisierte `VEC2`-Partitionen für `space_new` + `fsync(vec_files)` + `fsync_dir` **(Barriere B2)** und persistiert `backfill_cursor_seq` in `MNF2` + `fdatasync(mnf_fd)` **(Barriere B3)**. _Abbruchverhalten:_ Nach Absturz setzt Backfill exakt ab `backfill_cursor_seq` wieder auf.
    
3. **Atomarer Cutover & verzögerte Alt-Löschung:** Nach Schatten-Evaluation schaltet ein einzelner `MNF2`+`SBK2`-Commit **(Barriere B4)** den Query-Alias atomar von `space_old` auf `space_new`. `space_old` bleibt für das Rollback-Fenster intakt und wird danach via O(1)-Segment-Drop entfernt **(Barriere B5)**. _Abbruchverhalten:_ Zu jedem Zeitpunkt bedient exakt ein konsistenter Vektorraum alle Anfragen; stille Dimensions-/Modellmischung ist ausgeschlossen.
    

### Protokoll 6: MVCC-Lese-, Bitemporal- und Anytime-Abrufpfad

1. **Snapshot-Eröffnung & Lease-Bindung:** `begin_snapshot(lease_ms)` pinnt atomar die aktuelle `visible_commit_seq` (`Acquire`-Ordering), trägt das Lease (max. 30 s, ≤FADE-Frist) in die 64-Shard-Registry ein und liest `mono_start = ClockPort::monotonic_ms()`. _Barriere:_ Keine (reiner Lesevorgang). _Abbruchverhalten:_ Lease verfällt automatisch bei Prozessende.
    
2. **Krypto- und Filter-Prüfung:** Vor jedem Rückgabewert prüft der Leser (a) `now_mono <= lease_deadline` (sonst `SnapshotExpired`), (b) `RevokedScope`-Tabelle (bei Treffer sofort `KeyScopeRevoked`, selbst während laufendem Lease!), (c) `BitemporalStamp` (`valid_from_ms <= t_query < valid_until_ms` und `commit_seq <= snap_seq < superseded_seq`), (d) `TrustLevel >= min_trust` und fehlendes Quarantäne-Flag.
    
3. **Hierarchischer Datenabruf mit End-to-End-Prüfung:** Point-Gets durchsuchen MemTable → Immutable MemTable → L0–L3 (`KSM2` über partitionierte Ribbon-Filter im 36-MiB-Block-Cache); Werte >256 B lösen exakt einen 4-KiB-aligned `pread` im Ziel-`VLG2` aus. Jeder gelesene Block passiert `CRC32C` + `Poly1305`-Verifikation; jeder Prüfsummenfehler liefert `BitrotDetected`. Vektor- (`VEC2`) und BM25-Suchen (`FTS2`) prüfen nach jedem Cluster bzw. Block `ClockPort::monotonic_ms() < query_deadline` und liefern bei Fristablauf deterministisch `Completeness::Partial`.
    

---

## Teil 7: Nachweisbare Löschung, Kryptografie, Schlüsselverwaltung und EU-Rechtsrahmen

### Physikalische Grenzen auf Flash-Speicher

Das Überschreiben einzelner Dateien löscht Daten auf SSDs und eMMC nicht zuverlässig. Wei et al. (FAST 2011) wiesen durch direkte NAND-Chip-Analyse nach, dass FTL-Out-of-Place-Updates und 6–25 % Overprovisioning bis zu **16 veraltete Kopien** kleiner Dateien im Flash zurücklassen; Dateisystem-Löschung ließ 4,3–91,3 % und selbst 100-faches Überschreiben noch **79–87 %** der Daten wiederherstellbar. Neuere FTL-Sicherheitsanalysen (2026) bestätigen, dass Garbage Collection und Wear Leveling außerhalb der Host-Kontrolle stattfinden und der FTL-Controller nicht als vertrauenswürdige Löschinstanz gelten darf.

  

### Dreistufige Schlüsselhierarchie und Einweg-KEK-Ratchet

AEGIS-KV kombiniert das SAFE-Prinzip (sofortige Schlüsselvernichtung plus nachgelagerte physische Bereinigung) mit einer dreistufigen Schlüsselhierarchie auf Basis von `XChaCha20-Poly1305` und `BLAKE3` (alle Schlüssel im RAM gekapselt in `Zeroizing<[u8; 32]>`):

  

1. **Root Master Anchor (****`KeyAnchorPort`****):** Auf Jetson Orin/Thor (OP-TEE fTPM 2.0) oder Plattformen mit TPM 2.0 / eMMC RPMB liegt der aktuelle `KEK_epoch` (32 B) versiegelt in einem TPM2-NV-Index mit Hardware-Monoton-Zähler bzw. in der RPMB-Partition. Auf Geräten ohne Hardware-Sicherheitsmodul dient eine isolierte Dual-Slot-Ankerdatei im Linux Kernel Keyring / `fscrypt`-Pfad als Fallback (im `doctor()`-Bericht explizit als „ohne HW-Anti-Rollback“ ausgewiesen).
    
2. **Einweg-geratcheter** **`KEK_e`****:** Verschlüsselt den `CTKV`-Keyring-Vault und authentifiziert `SBK2`. Bei jeder Kryptolöschung wird `KEK_{e+1}` über eine Einweg-KDF abgeleitet, `CTKV` ohne die gelöschten DEKs neu verschlüsselt und `KEK_e` im Root-Anker zerstört. Dadurch bleiben auch alte physische FTL-Kopien früherer `CTKV`-Seiten nach dem Ratchet kryptografisch unlesbar.
    
3. **`DEK(KeyScope, Epoch)`****:** Jede Subjekt-, Mandanten- oder Missions-Einheit (`KeyScope`) erhält je Zeitepoche einen eigenen 256-Bit-DEK. Abgeleitete Indizes und Konsolidierungen werden über den Provenienz-Rückwärtsindex zwangsweise derselben Löschkaskade unterworfen; bei geteilten Indexblöcken blockiert die `RevokedScope`-Tabelle sofort jeden Abruf, während Stufe 2 (FADE-Rewrite) die physische Entfernung fristgerecht durchsetzt.
    

Laut eigener Leistungsnachrechnung (`[R]`, konservativ angesetzt mit 400 MB/s `XChaCha20-Poly1305` auf ARM64, 800 MB/s NVMe / 100 MB/s eMMC sequenziell plus `fsync`) misst `CTKV` bei **10.000 aktiven DEKs nur 468,8 KiB** — ein vollständiger KEK-Ratchet dauert geschätzt **~3,5 ms auf NVMe** bzw. **~9,7 ms auf eMMC** (bei 100.000 DEKs / 4,69 MiB: **~19 ms auf NVMe** bzw. **~61 ms auf eMMC**). Diese Werte sind in Phase 3 auf Zielhardware zu verifizieren.

  

### Rechtliche und normgerechte Einordnung (NIST SP 800-88 Rev. 2 & EU-DSGVO / EDPB 02/2025)

**NIST SP 800-88 Rev. 2 (veröffentlicht am 26. September 2025):** Die neue Revision verweist für gerätespezifische physische Verfahren auf IEEE 2883-2022 und belässt _Cryptographic Erase (CE)_ als einziges direkt im Standard behandeltes Verfahren. Laut den Fachauswertungen zu Rev. 2 gilt CE jedoch nur als _Purge_, wenn (a) sensible Daten niemals zuvor im Klartext auf dem Medium gespeichert waren (_Encrypt-from-Birth_, in AEGIS-KV ab Byte 0 erzwungen), (b) ≥128 Bit Sicherheitsstärke genutzt werden (AEGIS-KV: 256 Bit), (c) keine Schlüsselkopien in Backups oder Escrows überleben und (d) technische **Verification** und organisatorische **Validation** samt Nachweisdokumentation sauber getrennt erfolgen. Für jahrzehntelang vertrauliche Daten warnt Rev. 2 ausdrücklich vor Quanten- und Algorithmenrisiken bei reinem CE.

  

**EU-DSGVO Art. 17 & EDPB Guidelines 02/2025 v2 (7. Juli 2026):** Die überarbeiteten EDPB-Leitlinien zu Blockchain-Technologien formulieren für unveränderliche Speicherstrukturen eine hochrelevante Rechtsdoktrin: **Verschlüsselte Daten und gesalzene Hashes bleiben personenbezogene (pseudonymisierte) Daten**. Eine Schlüsselvernichtung kann verbleibenden Chiffretext nur dann effektiv anonymisieren, wenn weder direkte noch indirekte Identifikation möglich bleibt, und der EDPB warnt ausdrücklich vor vier Bruchstellen reiner Kryptolöschung: künftigem Fortschritt bei Entschlüsselungstechniken bei dauerhafter Aufbewahrung, Algorithmenbruch, vorheriger Schlüsselkompromittierung sowie schwachen Salts. Zugleich verdeutlicht die Dissertation von Chakraborty (UC Irvine, 2026) die **semantische Lücke**: Ohne Kaskaden-Löschung abgeleiteter Fakten und Abhängigkeiten lassen sich gelöschte Primärwerte über Restdaten re-inferieren.

  

Aus beiden Befunden folgt zwingend: **Nur die zweistufige Kombination aus sofortigem KEK-Ratchet, Provenienz-Kaskade und fristgebundener physischer FADE-Bereinigung** eliminiert dauerhafte Chiffretext-Retention und abgeleitete Reste gleichzeitig. Sie bildet eine technisch belastbare Grundlage für Art.-17-Prozesse, ersetzt jedoch keine rechtliche Gesamtprüfung durch Datenschutzbeauftragte.

  

---

## Teil 8: Disk-basierte Vektor- und Volltextindizes sowie Agenten-Gedächtnismodell

### Nachweis des 128-MiB-RAM-Budgets bei 10 Millionen Datensätzen

Sämtliche Speicherpools von AEGIS-KV sind durch explizite Byte-Kontingente in `StoreConfig` gedeckelt und summieren sich in der geschlossenen Modellrechnung bei 10.000.000 Datensätzen auf **112,0 MiB** (inkl. 20 % Runtime-/Allocator-Reserve), sodass **16,0 MiB Sicherheitsreserve** bis zum harten 128-MiB-Limit verbleiben. Unpartitionierte Bloom-Filter für 10 Mio. Schlüssel (11,9 MiB bei 10 bpk; Ribbon 8,3 MiB bei 7 bpk) werden bewusst nicht dauerhaft gepinnt, sondern partitioniert im 36-MiB-Block-Cache bedarfsgerecht vorgehalten.

  

### Disk-basierte Vektorsuche (IVF-RaBitQ-LIRE) auf ARM64

Graph-basierte Disk-Vektorindizes (DiskANN, PipeANN, Filtered-DiskANN) stoßen bei Agenten-Gedächtnissen auf zwei grundsätzliche Grenzen: Erstens zeigt das KuroANN-Preprint (November 2026), dass selektive Metadatenfilter (wie Mandant, Zeitfenster oder Vertrauensstufe) Graph-Traversierungspfade zerschneiden, sodass PipeANN-Post und Filtered-DiskANN unter 0,90 Recall fallen oder im Durchsatz einbrechen. Zweitens speichern ANN-Graphen nur ausgehende Adjazenzlisten, was In-Place-Löschungen erschwert und zu Graph-Degeneration führt. Auch das RaBitQ-SSD-Preprint (Oktober 2026) liefert zwar beeindruckende 0,87 ms P99 auf Wiki-10M (37,9 gelesene 4-KB-Seiten/Query), behandelt aber weder dynamische Löschungen noch passt sein RAM-Präfix (343–572 MiB bei 10 Mio. Vektoren) in unser 128-MiB-Limit.

  

AEGIS-KV kombiniert deshalb **Cluster-Partitionierung mit lokalem LIRE-Split/Merge** aus SPFresh (SOSP 2023) mit **zweistufiger Rotations-Quantisierung**: Im RAM liegen ausschließlich K = 16.384 SQ8-quantisierte Grobzentroide (**12,12 MiB** bei 768-d; **6,12 MiB** bei 384-d). Auf Platte enthält jeder Cluster zunächst sequenzielle Stage-1-Blöcke (1-Bit-RaBitQ nach Gao & Long, SIGMOD 2024, plus 64-Bit-`filter_mask` zur Vorfilterung vor jedem Refine-Read), direkt gefolgt von Stage-2-Blöcken mit **4-Bit- oder 8-Bit-Fast-Rotational-Scalar-Quantization** statt Extended RaBitQ — dies umgeht die exponentielle Kodierkomplexität O(2^B · D · log D) von E-RaBitQ. Ein Entwicklerbericht von Weaviate (August 2025, gemessen auf Apple-Silicon arm64) berichtet für 3-Runden-Pseudozufallsrotation + 8-Bit-SQ eine Kodierzeit von ~7 µs pro 1.536-d-Vektor bei 98,74–99,40 % Recall@10/20; da dies ein Hersteller-Benchmark auf Darwin-ARM64 ist, wird die reale Linux-Cortex-A78AE-/Neoverse-V3AE-Kodierzeit in Phase 4 unabhängig vermessen.

  

Wächst ein Cluster durch Einfügungen über 2× Zielgröße (~1.220 Vektoren) oder schrumpft er durch Löschungen unter 0,25× Zielgröße, teilt oder verschmilzt das LIRE-Protokoll lokal genau diesen Cluster innerhalb des 8-MiB-Scratch-Puffers. Die I/O-Modellrechnung (`[R]`) für 10 Mio. Vektoren (K = 16.384, `nprobe = 16`) enthüllt eine entscheidende Hardware-Differenzierung zwischen eMMC 5.1 (QD = 1) und UFS 3.1 / NVMe (QD = 4–8):

  

Entsprechend wählt `ReadProfile::AutoDetect` auf eMMC automatisch `ContiguousCluster` (senkt die geschätzte 768-d-Latenz von 54,5 ms auf 33,2 ms) und auf UFS/NVMe `SplitRefine` (1,43–3,40 ms).

  

### Disk-basierte Volltextsuche (`FTS2`) und Agenten-Gedächtnismodell

Im Volltextpfad bleiben der bewährte deutsche Analyzer und die BM25-Bewertung von `contextra-text` erhalten. Die Persistenz erfolgt in mehrstufig kompaktierten `FTS2`-Segmenten (max. 3 Tiers, geschätzte AppWA ~3,5×) mit **exaktem Block-Max MaxScore / Block-Max WAND** und 1-Byte-Subblock-Obergrenzen: Aktuelle Evaluationen (CIKM 2026 und das Preprint arXiv 2611.28555) zeigen, dass Block-Max-Verfahren ohne Recall-Verlust und ohne Tuning-Parameter auf 8,8 Mio. Passagen im Bereich von 1–9 ms (Single-Thread) arbeiten und 1,5–3,6× kompakter sind als approximative Sparse-Indizes. Die im RAM gehaltene Sparse-Ankertabelle belegt 4,0 MiB.

  

Die spezifischen Speicheranforderungen langlebiger Agenten und Roboter (P-01 bis P-15 `[A]`) sind direkt im Kernformat verankert. Für **Bitemporalität** trennt `KSM2` konsequent Gültigkeitszeit (`valid_from_ms..valid_until_ms`) und Transaktionszeit (`commit_seq..superseded_seq`). Eine Branchenübersicht (Mnemoverse, Juli 2026) berichtet, dass gemessene LLMs bei reiner Datumsarithmetik nur 13,5–16 % Genauigkeit erreichen und unter sieben untersuchten Systemen einzig Zep/Graphiti ein dokumentiertes bitemporales Modell ausliefert; daher führt der Speicherkern sämtliche Zeitintervall- und As-of-Abfragen deterministisch selbst aus. Dem Prinzip **„Preserve at Write, Resolve at Read“** (DISCERN-Preprint, November 2026) folgend werden Roh-Episoden im `VLG2` niemals destruktiv verschmolzen; Konsolidierungen erzeugen neue Einträge mit expliziten `DerivedFrom`-Kanten im Provenienz-Namespace, sodass fehlerhafte Zusammenfassungen jederzeit verlustfrei revidierbar bleiben.

  

Gegen **indirekte Gedächtnisvergiftung** (AM-Sentry/GhostWriter-Preprint, Juli 2026; OWASP ASI01:2026) schützt das verpflichtende `ProvenanceEnvelope` (`TrustLevel`, `ScopeCeiling`, `origin_hash`, `unverified_ttl_ms`) sowohl beim Schreiben als auch direkt in der 64-Bit-`filter_mask` jedes `VEC2`-Eintrags. Über `quarantine_origin()` werden vergiftete Roh- und abgeleitete Sätze in einer einzigen atomaren Transaktion isoliert und über **Rejected-Value-Tombstones** gegen stille Re-Extraktion gesperrt. Für **Anytime-Abruf** prüfen sämtliche Suchschleifen nach jedem Cluster bzw. Block die über `ClockPort::monotonic_ms()` vorgegebene Deadline.

  

---

## Teil 9: Rust-API-Signaturen, Port-Verträge und Baustein-Audit

### Port-Verträge (`contextra-ports` – einzige Schnittstelle zur OS-Insel)

```rust
#![forbid(unsafe_code)]

pub type FileHandleId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenMode {
    ReadOnly,
    ReadWriteCreate,
    WriteNewAtomic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdviseHint {
    Sequential,
    Random,
    DontNeed { offset: u64, len: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteLifetimeHint {
    ShortWalL0,
    MediumEpochVLog,
    LongConsolidatedIndex,
}

pub trait StoragePort: Send + Sync {
    fn open(&self, rel_path: &str, mode: OpenMode) -> Result<FileHandleId, IoPortError>;
    fn preallocate_zeroed(&self, fd: FileHandleId, len: u64) -> Result<(), IoPortError>;
    fn pread_exact(&self, fd: FileHandleId, offset: u64, buf: &mut [u8]) -> Result<(), IoPortError>;
    fn pwrite_all(&self, fd: FileHandleId, offset: u64, buf: &[u8]) -> Result<(), IoPortError>;
    fn fdatasync(&self, fd: FileHandleId) -> Result<(), IoPortError>;
    fn fsync_file(&self, fd: FileHandleId) -> Result<(), IoPortError>;
    fn fsync_dir(&self, rel_dir: &str) -> Result<(), IoPortError>;
    fn rename_atomic(&self, from: &str, to: &str) -> Result<(), IoPortError>;
    fn unlink(&self, rel_path: &str) -> Result<(), IoPortError>;
    fn close(&self, fd: FileHandleId) -> Result<(), IoPortError>;
    fn advise(&self, fd: FileHandleId, hint: AdviseHint) -> Result<(), IoPortError>;
    fn set_write_hint(&self, fd: FileHandleId, hint: WriteLifetimeHint) -> Result<(), IoPortError>;
    fn stat_free_bytes(&self) -> Result<u64, IoPortError>;
    fn list_dir(&self, rel_dir: &str) -> Result<Vec<String>, IoPortError>;
    fn acquire_exclusive_lock(&self, rel_path: &str) -> Result<FileHandleId, IoPortError>;
}

pub trait ClockPort: Send + Sync {
    /// Strikt monoton (z. B. CLOCK_MONOTONIC); niemals Wanduhr für Protokoll-Logik.
    fn monotonic_ms(&self) -> u64;
    /// Nur informativ für Audit-Zertifikate, niemals für Ordnung oder FADE-Fristen.
    fn wall_clock_unix_ms(&self) -> Option<i64>;
}

pub trait RngPort: Send + Sync {
    fn fill_bytes(&self, dest: &mut [u8]) -> Result<(), CryptoPortError>;
}

pub trait KeyAnchorPort: Send + Sync {
    fn read_kek(&self, expected_epoch: u64) -> Result<ZeroizedKey32, KeyAnchorError>;
    /// Phase 1: Staged neuen KEK ohne den alten zu zerstören (Crash-sicher).
    fn stage_next_kek(&self, next_epoch: u64, next_kek: &ZeroizedKey32) -> Result<(), KeyAnchorError>;
    /// Phase 2: Aktiviert next_epoch atomar und löscht/überschreibt prev_epoch unwiderruflich.
    fn commit_ratchet(&self, next_epoch: u64, anti_rollback_val: u64) -> Result<(), KeyAnchorError>;
    fn read_anti_rollback_counter(&self) -> Result<Option<u64>, KeyAnchorError>;
}
```

### Öffentliche Kern-API von `contextra-store` v2 (`#![forbid(unsafe_code)]`, Panic-frei)

```rust
#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommitSeq(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyScopeId(pub [u8; 16]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EmbeddingSpaceId(pub [u8; 32]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustLevel {
    UntrustedTool = 0,
    ConsolidatedLlm = 1,
    UserDirect = 2,
    VerifiedSensor = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitemporalStamp {
    pub valid_from_ms: i64,
    pub valid_until_ms: i64,
    pub commit_seq: CommitSeq,
    pub superseded_seq: Option<CommitSeq>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvenanceEnvelope {
    pub trust: TrustLevel,
    pub scope_ceiling: KeyScopeId,
    pub origin_hash: [u8; 16],
    pub unverified_ttl_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreHealth {
    Healthy,
    LowSpaceReadOnly { free_bytes: u64 },
    PoisonedReadOnly { failed_op: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    DurabilityFailure(&'static str),
    BitrotDetected { file: String, offset: u64 },
    RollbackDetected { expected_min: u64, observed: u64 },
    KeyAnchorMismatch { expected_epoch: u64 },
    CorruptSuperblock,
    OutOfSpace { required: u64, available: u64 },
    EmbeddingSpaceMismatch { expected: EmbeddingSpaceId, actual: EmbeddingSpaceId },
    KeyScopeRevoked(KeyScopeId),
    SnapshotExpired(CommitSeq),
    StorePoisoned(StoreHealth),
    InvalidArgument(&'static str),
}

pub struct ContextraStore<S: StoragePort, C: ClockPort, R: RngPort, K: KeyAnchorPort> {
    _marker: core::marker::PhantomData<(S, C, R, K)>,
}

impl<S: StoragePort, C: ClockPort, R: RngPort, K: KeyAnchorPort> ContextraStore<S, C, R, K> {
    pub fn open(cfg: StoreConfig, storage: S, clock: C, rng: R, anchor: K) -> Result<Self, StoreError>;
    pub fn health(&self) -> StoreHealth;
    pub fn commit(&self, batch: WriteBatch, sync: SyncPolicy) -> Result<CommitSeq, StoreError>;
    pub fn begin_snapshot(&self, lease_ms: u64) -> Result<ReadSnapshot<'_, S, C, R, K>, StoreError>;
    pub fn erase_scope(&self, scope: KeyScopeId, policy: ErasurePolicy) -> Result<ErasureReceipt, StoreError>;
    pub fn erase_cascade(&self, root_key: &[u8], policy: ErasurePolicy) -> Result<ErasureReceipt, StoreError>;
    pub fn quarantine_origin(&self, origin_hash: [u8; 16], reject_claim_hashes: &[[u8; 32]]) -> Result<CommitSeq, StoreError>;
    pub fn verify_erased(&self, receipt: &ErasureReceipt) -> Result<VerificationReport, StoreError>;
    pub fn run_maintenance_step(&self, max_budget_ms: u64) -> Result<MaintenanceStats, StoreError>;
    pub fn register_embedding_space(&self, manifest: EmbeddingSpaceManifest) -> Result<EmbeddingSpaceId, StoreError>;
    pub fn switch_active_embedding_space(&self, space: EmbeddingSpaceId) -> Result<CommitSeq, StoreError>;
    pub fn doctor(&self, mode: DoctorMode) -> Result<DoctorReport, StoreError>;
    pub fn close(self) -> Result<(), StoreError>;
}
```

### Audit der Rust-Bausteine (Stand Dezember 2026)

|**Crate / Baustein**|**Version (Stand Ende 2026)**|**Lizenz**|**Reife, Wartungslage & `unsafe`-Status**|**Entscheidung**|
|---|---|---|---|---|
|`chacha20poly1305` (RustCrypto)|`0.11.0`|MIT / Apache-2.0|Aktiv gepflegt; NCC-Group-Audit (Feb. 2020, 5 Personentage, keine signifikanten Befunde); `force-soft` eliminiert SIMD-`unsafe`; konstantzeitfähig auf ARM64 ohne AES-CE.|**GEWÄHLT** (AEAD `XChaCha20-Poly1305` in `contextra-crypto`).|
|`blake3`|`1.8.7`|CC0 / Apache-2.0|Aktiv gepflegt; Feature `pure` (reines Safe-Rust ohne C/ASM) + Feature `zeroize`; Hashing, KDF & Keyed-MAC.|**GEWÄHLT** (`default-features = false, features = ["pure", "zeroize"]`).|
|`hkdf` / `sha2`|`0.13.0` / `0.11.3`|MIT / Apache-2.0|Aktiv gepflegt, RustCrypto-Standard.|**OPTIONAL** (nur bei externer KDF-Interoperabilität; intern genügt `blake3::derive_key`).|
|`zeroize`|`1.9.1`|MIT / Apache-2.0|Standard-Crate; minimales `volatile`-`unsafe` gegen Compiler-Wegoptimierung.|**GEWÄHLT** (gekapselt in `contextra-crypto`).|
|`lz4_flex`|`0.12.1`|MIT|Default-Features `safe-encode` + `safe-decode` nutzen **null** **`unsafe`**; deutlich schneller als Safe-`ruzstd` (3× langsamer als `libzstd`) und ohne C-Unsoundness (`zstd-sys` hatte 13 Advisories bis 0.14).|**GEWÄHLT** (Kompression vor AEAD).|
|Pure-Safe CRC32C vs. `crc32fast`|`crc32fast 1.5.6`|MIT / Apache-2.0|`crc32fast` liefert IEEE-CRC32 (mit SIMD-`unsafe`). Für Castagnoli-CRC32C ohne `unsafe`: ~80 LoC Slicing-by-8 Pure-Safe-Rust im Kern, Kani-verifiziert (Durchsatz auf ARM64 in Phase 1 messen `[A]`).|**EIGENBAU (80 LoC Safe CRC32C)** statt externer Crate.|
|`std::sync` vs. `arc-swap` / `parking_lot`|`arc-swap 1.9.5` / `parking_lot 0.12.5`|MIT / Apache-2.0|`std::sync::{RwLock, Mutex}` (Poisoning explizit als `StorePoisoned`, kein `unwrap`) vermeidet zusätzliche `unsafe`-Abhängigkeiten.|**GEWÄHLT:** **`std::sync`** (`arc-swap` nur nach Contention-Messung).|
|`orion`, `rustix`, `memmap2`, `io-uring`|`orion 0.18.1` u. a.|MIT / Apache-2.0|`orion`: kein Dritt-Audit + `RUSTSEC-2026-0428`; `rustix`: `RUSTSEC-2026-0486`; `memmap2`: UB/SIGBUS/UMA-Risiko; `io-uring`: CVE-2026-73849 & DMA-`unsafe`.|**ABGELEHNT** für v1.|

---

## Teil 10: Systematischer Gegenangriff (Red-Teaming) und Entwurfsänderungen

Jede Komponente von AEGIS-KV wurde gezielt gegen sämtliche elf vorgegebenen Fehlerszenarien angegriffen. Überall, wo ein naiver Erstentwurf versagte, dokumentiert die folgende Matrix die aufgedeckte Schwachstelle und die konkrete, in die Teile 5–9 eingearbeitete Entwurfsänderung.

  

|**Nr.**|**Angriffsszenario**|**Schwachstelle im Erstentwurf**|**Konkrete Entwurfsänderung im finalen Entwurf**|
|---|---|---|---|
|1|**Stromausfall an jedem Protokollschritt** (inkl. 512-B-Shorn-Write und fehlendem Dir-Sync)|Ein partieller 512-B-Write auf recyceltem Platz hätte alte Datenreste unbemerkt gelassen; zudem drohte bei KEK-Ratchet zwischen `SBK2`-Switch und Anker-Update ein nicht-atomarer Schlüsselsprung.|(a) Striktes Verbot von In-Place-Segment-Recycling (immer neue `seg_id + 1` mit Null-Vorallokation); (b) `tail_sentinel` am Ende jedes 4-KiB-Frames (`4092..4096`); (c) **Zwei-Phasen-****`KeyAnchorPort`** (`stage_next_kek` vor `SBK2`, `commit_ratchet` nach `SBK2` mit idempotentem Recovery-Abschluss).|
|2|**Stille Bitfäule (Silent Data Corruption)**|Ein Bitflip in einem selten gelesenen kalten Segment bliebe monatelang unentdeckt; zudem hätte ein naiver WAL-Scanner einen defekten mittleren Frame als reguläres Ende missverstehen können.|(a) Obligatorische `CRC32C`+`Poly1305`-Prüfung bei jedem Lesen; (b) WAL-Recovery unterscheidet streng zwischen **Torn Tail** (nur am Dateiende) und **Mid-Log-Corruption** (vor gültigem Folge-`COMMIT_END` → harter Fehler `BitrotDetected`); (c) zyklischer Hintergrund-**Scrubber** in `run_maintenance_step()`/`doctor()`.|
|3|**Volle Platte (****`ENOSPC`****)**|Bei 0 Byte freiem Speicher scheiterten selbst `erase_scope()` und Compaction, weil kein neuer `CTKV`-/Manifest-/`SBK2`-Block mehr geschrieben werden konnte (**Delete-Deadlock**).|Einführung der vorallokierten **64-MiB-Reserve-Datei** **`RESERVE.pad`**. Unterhalb von 32 MiB freiem Platz sperrt der Store reguläre Commits (`LowSpaceReadOnly`), gibt aber `RESERVE.pad` temporär frei, sodass Löschungen, KEK-Ratchets und raumschaffende Compaction garantiert durchlaufen und `RESERVE.pad` danach wiederherstellen.|
|4|**`fsync`****-Fehler (****`EIO`** **/ Linux** **`errseq_t`****)**|Jeder Retry eines gescheiterten `fdatasync`/`fsync` hätte auf ext4/XFS fälschlich Erfolg gemeldet und stummen Datenverlust erzeugt.|**Absolutes Retry-Verbot.** Jeder Sync-Fehler setzt atomar `StoreState::PoisonedReadOnly`, schließt alle Schreib-FDs sofort, blockiert jedes Vorrücken von `visible_commit_seq`/`SBK2` und gibt `DurabilityFailure` ohne Panic zurück.|
|5|**Vorwärts- und Rückwärts-Uhrsprung** (NTP / leere RTC-Batterie)|Nutzung von Wanduhr-Timestamps für Versionen, Leases oder FADE-Fristen hätte bei Rückwärtssprung Löschfristen ausgesetzt oder MVCC-Sichtbarkeit gebrochen.|**Strikte Wanduhr-Freiheit im Kern:** Ordnung und MVCC laufen ausschließlich über `CommitSeq`; FADE-Fristen und Leases nutzen ausschließlich `ClockPort::monotonic_ms()` (beim Neustart auf `last_persisted_mono + 1` hochgezogen, sodass Fristen über Reboots hinweg monoton bleiben).|
|6|**Löschen während Compaction & langem Leser** (RocksDB-Snapshot-Falle)|Ein langlebiger Backup-/Analyse-Leser konnte Tombstones und tote Segmente unbegrenzt pinnen; parallel gestartete Compaction konnte einen währenddessen gelöschten Satz unbemerkt in einen neuen Run kopieren.|(a) Hartes **Snapshot-Lease** (Standard 30 s, ≤FADE-Frist); (b) Sofortsperre über `RevokedScope`-Tabelle entzieht selbst aktiven Lesern unmittelbar den Zugriff (`KeyScopeRevoked`); (c) Atomarer Abgleich der Compaction-Ausgabe gegen `revoked_deks` vor Manifest-Switch markiert betroffene neue Runs sofort wieder für FADE-Abbau.|
|7|**Schlüsselverlust** (TPM-Reset / verlorener Root-Key)|Fehlgeschlagene Authentifizierung im Superblock war zunächst nicht eindeutig von Dateisystem-Bitfäule unterscheidbar.|Gestufte Prüfung in `SBK2`: `header_crc32c` wird **vor** `sbk_mac` ausgewertet — gültige CRC32C bei ungültigem MAC meldet eindeutig `KeyAnchorMismatch` statt `CorruptSuperblock`. Bei vollständigem Verlust des Root-Keys bleibt der Store gewollt unlesbar.|
|8|**Rollback eines alten Speicherabbilds** (Offline-Replay eines Vortags-Backups)|Ein vollständiges Alt-Abbild bestand alle internen Prüfsummen und MACs und hätte bereits gelöschte Daten still wiederhergestellt.|Bindung von `SBK2.anti_rollback_counter` an `KeyAnchorPort::read_anti_rollback_counter()` (TPM 2.0 NV Monotonic Counter bzw. eMMC RPMB), zwingend inkrementiert bei jedem KEK-Ratchet. Alt-Abbilder werden beim Start mit `RollbackDetected` blockiert (ohne HW-Zähler explizit als Nicht-Garantie ausgewiesen).|
|9|**Gedächtnisvergiftung (Memory Poisoning)**|Vergiftete Tool-Ausgaben konnten über konsolidierte Fakten und Vektorähnlichkeit dauerhaft in künftige Agenten-Entscheidungen einsickern und nach Löschung erneut extrahiert werden.|Verpflichtendes `ProvenanceEnvelope` + `TrustLevel` + `unverified_ttl_ms` bis in die `VEC2`-`filter_mask`; atomare Kaskaden-Quarantäne via `quarantine_origin()`; **Rejected-Value-Tombstones** blockieren erneute Extraktion bekannter Fehlangaben.|
|10|**10 Mio. Sätze Skalierung**|Unpartitionierte Filter (11,9 MiB), unbegrenztes Manifest-Log und wachsende IVF-Cluster hätten RAM und Suchlatenz schrittweise überfahren.|Partitionierte Ribbon-Filter im 36-MiB-Block-Cache; Manifest-Kompaktierung ab 4 MiB; LIRE-Cluster-Split/Merge hält ~610 Vektoren/Cluster; 4-stufiger Key-LSM begrenzt Suchtiefe.|
|11|**128 MiB RAM-Limit & Jetson Unified Memory**|Selbst bei eingehaltenem Userspace-RSS (112,0 MiB) hätte ungepuffertes Lesen/Compaction über den Linux Page Cache Gigabyte an Unified Memory auf Jetson Thor belegt.|Harte Pool-Obergrenzen (Summe 112,0 MiB gemäß Budget-Aufschlüsselung in Teil 8), Verbot von `mmap` sowie `AdviseHint::DontNeed` nach jedem 1-MiB-Compaction-/GC-/Scan-Chunk und beim Schließen alter Segmente.|

---

## Teil 11: Verifikationsstrategie, Abnahmekriterien und explizite Nicht-Garantien

### Vierstufige Verifikation für eine Einzelperson mit KI-Agenten

Die Verifikationsarchitektur kombiniert deterministische Simulation, leichtgewichtige formale Methoden und Hardware-in-the-Loop-Tests so, dass sämtliche CI-Läufe in unter 25 Minuten durchlaufen und durch eine einzelne Person pflegbar bleiben.

  

Auf **Stufe 1 (Deterministische Simulation,** **`FaultSimFs`** **in** **`contextra-testkit`****, CI ~3–5 min)** ersetzt ein rein sicherer In-Memory-Simulator die OS-Insel über `contextra-ports` (analog Turso/Limbo und ALICE). Er trennt Dirty Page Cache von dauerhaften Disk-Sektoren, injiziert 512-B-Shorn-Writes, Sektor-Umordnung vor `fdatasync`, fehlende `fsync_dir`-Aufrufe, Linux-`errseq_t`-`EIO` (inklusive nachfolgendem fälschlich erfolgreichem `fsync`), byte-genaues `ENOSPC` und Uhrsprünge. Ein differentielles `BTreeMap`-Referenzorakel prüft nach jedem simulierten Absturz die exakte Präfix-Konsistenz anhand reproduzierbarer 64-Bit-Seeds.

  

Auf **Stufe 2 (Formale Protokollprüfung mit Quint + Apalache, ~300 LoC, CI ~2 min)** verifiziert eine ausführbare Quint-Spezifikation (moderne TLA+-Oberfläche mit Apalache-Checker, eingesetzt in DISC-2026-Protokollbeweisen und im ThoughtWorks Tech Radar Nov. 2026 empfohlen) die drei kritischen Zustandsmaschinen auf Safety-Invarianten: Ping-Pong-Superblock-Wechsel (`Superblock.qnt`), Zwei-Phasen-KEK-Ratchet (`Ratchet.qnt`) und MVCC-Lease/FADE-Reclamation (`FadeMvcc.qnt`).

  

Auf **Stufe 3 (Bitgenaue Rust-Verifikation mit Kani + Bolero, ~30–50 Harnesses, CI ~15–20 min)** beweist das AWS-Model-Checking-Werkzeug Kani (ASE 2026: 34 Harnesses in Firecracker laufen in 21 min, 10 in `zerocopy` in 3 min; in `Hifitime` mit KI-Assistenten auf 153 Harnesses skaliert) die Abwesenheit von Panics (Overflow, Slice-Bounds, Division durch Null) sowie Roundtrip-Kontrakte für alle Binär-Codecs, die Safe-CRC32C-Routine und die bitemporale Intervall-Arithmetik. Kanis bekannte Grenzen (sequenzieller Code, Loop-Unwinding-Schranken, kein Stacked-Borrows-Modell) werden dabei respektiert: Concurrency prüft Stufe 1/2, und im `#![forbid(unsafe_code)]`-Kern entfallen Aliasing-UB-Risiken. Über Bolero laufen dieselben Harnesses zusätzlich als Fuzzer.

  

Auf **Stufe 4 (Hardware-in-the-Loop-Abnahme vor Release)** durchläuft der Store mindestens 1.000 echte geschaltete Stromausfall-Zyklen sowie `dm-flakey`/`dm-dust`-Fehlerinjektionen auf `x86_64`-NVMe, Jetson Orin/Thor (mit GPU-VLM-Parallelbetrieb unter `cgroup memory.max = 128M`) und Cortex-A eMMC unter Messung von RSS, `smartctl`/EXT_CSD-Schreibvolumen, P99-Latenz und Recall@10.

  

### Explizite Nicht-Garantien (Was auch AEGIS-KV NICHT garantiert)

1. **Lügende Speicher-Firmware ohne PLP:** Bestätigt ein Controller `FLUSH`/`FUA`, während Daten im flüchtigen Cache verbleiben (empirisch bei Consumer-NVMe beobachtet sowie in 14/17 Commodity-SSDs bei Zheng et al.), kann ein bereits bestätigter Commit bei Stromausfall verloren gehen. AEGIS-KV garantiert in diesem Fall Konsistenz und Korruptionserkennung, kann physikalisch nicht geschriebene Blöcke aber nicht wiederherstellen.
    
2. **Physische FTL-Chiffretext-Reste im NAND-Overprovisioning:** Bis der SSD-/eMMC-Controller ungültige Blöcke physisch löscht, verbleiben alte **Chiffretext**-Seiten im versteckten Flash-Bereich. Nach Stufe 1 (KEK-Ratchet) sind diese ohne die vernichteten 256-Bit-Schlüssel rechnerisch unlesbar (unter dem üblichen Vorbehalt künftiger Kryptanalyse bzw. Quantencomputer); physische Zell-Löschung erfordert Geräte-Sanitize nach IEEE 2883 oder physische Vernichtung.
    
3. **Offline-Image-Rollback ohne Hardware-Monoton-Zähler:** Fehlt auf dem Zielgerät ein TPM 2.0 NV-Zähler, eMMC RPMB oder ein externer Vertrauensanker, kann ein Angreifer mit Dateisystem-Vollzugriff das gesamte `data_dir` auf ein älteres konsistentes Abbild zurücksetzen, ohne dass ein rein lokaler Store dies erkennt.
    
4. **Harte Echtzeit-Garantien:** Linux-Scheduling, FTL-Garbage-Collection und `fdatasync`-Latenzen schließen harte Echtzeitgrenzen aus; der Store darf niemals im Robotik-Regelkreis laufen.
    
5. **Rechtliche Voll-Compliance und unmodellierte Inferenzpfade:** Technische Löschung und Provenienz-Kaskaden erfassen ausschließlich im Store deklarierte Ableitungen — weder undeclarierte externe statistische Korrelationen noch in Gewichten feingetunter externer LLMs gespeicherte Trainingsmuster. Rechtliche Konformität (DSGVO / EU AI Act) erfordert ergänzende organisatorische Validierung (NIST SP 800-88 Rev. 2).
    

---

## Teil 12: Rückverfolgbarkeitsmatrix, Entscheidungsregister und Bauplan

### Entscheidungsregister (Alternative, Grund, Kosten, Abnahmetest, Widerlegungskriterium)

|**ID**|**Entscheidung**|**Alternative(n)**|**Grund & Kosten**|**Abnahmetest**|**Widerlegungskriterium**|
|---|---|---|---|---|---|
|D-01|Eigenbau **AEGIS-KV**|`fjall 3.1` Adapter; `redb` CoW-B+Tree|Einziger Weg für volle Port-Deterministik, Fail-Closed-Fencing, NAND-WA ≤4× und Single-Root über alle Indizes. Kosten: ~12k LoC, ~16–20 Wochen Aufbau.|100.000 `FaultSimFs`-Crash-Seeds (0 Korruption) + `cargo-geiger` 0 `unsafe` in `contextra-store`.|Eigenbau überschreitet 18.000 LoC oder bricht 1-Person-Wartbarkeit.|
|D-02|**Sealed-WAL-as-VLog** (16 MiB) + Inline-Key-LSM (≤256 B)|Klassischer LSM; reines Tidehunter ohne Inline|Verbindet ~~1× Payload-WA mit Klein-Record-Leistung und O(1)-Epoch-Drop (AppWA ~2,9–3,3×). Kosten: VLog-GC (~~1.200 LoC).|10-Mio.-Write/Delete-Lauf: gemessene AppWA ≤3,5×, SA ≤1,40×.|Reales Payload-Histogramm (Dok. 07) zeigt >85 % Sätze ≤256 B (dann entfällt VLog-Gewinn).|
|D-03|**Fail-Closed Fencing** (`PoisonedReadOnly`)|`fsync`-Retry (korrupt); Panic (verletzt MUSS)|Eliminiert stillen Datenverlust durch gelöschte `errseq_t`-Flags ohne Prozessabsturz. Kosten: Aufrufer muss Read-Only/Reopen behandeln.|`FaultSimFs`-`EIO` mit anschließendem simulierten `Ok`-Retry: Store bleibt gesperrt, 0 stille Datenverluste.|Unter Linux-Page-Cache-Semantik nicht widerlegbar.|
|D-04|**Hybrid-Löschung** (KEK-Ratchet + FADE)|Nur Tombstones; reine Kryptolöschung ohne physischen Abbau|Sofortige Unlesbarkeit (<10 ms geschätzt) + Beseitigung dauerhafter Chiffretext-Retention gemäß EDPB 02/2025. Kosten: +10–25 % Compaction-I/O bei kurzen FADE-Fristen.|`erase_scope()` + Roh-Scan des `data_dir` nach `T_fade`: 0 Klartext- und 0 alte Chiffretext-Treffer; `CTKV`-Ratchet <15 ms (NVMe).|FADE-Frist <1 min erzeugt >50 % eMMC-Bandbreitenlast (dann Frist ≥1 h oder Wartungsfenster erzwingen).|
|D-05|**Disk-IVF-RaBitQ-LIRE**|In-Memory HNSW; DiskANN/PipeANN; Split-RaBitQ-RAM|Einzige Architektur mit 12,1 MiB RAM bei 10 Mio. × 768-d, filter-/löschfest. Kosten: Recall@10 ~92–96 % statt 99 % (über `nprobe` skalierbar).|10 Mio. 768-d in `cgroup 128M`: RSS ≤120 MiB, Recall@10 ≥0,92, p95 ≤5 ms (NVMe) / ≤40 ms (eMMC Contig), 50 % Streaming-Delete ohne Recall-Verlust >2 %.|Recall@10 <0,90 bei `nprobe ≤ 32` auf realen Contextra-Embeddings (dann Stage-2 auf 8-Bit-RotSQ umschalten).|
|D-06|**POSIX** **`pread`****/****`pwrite`** **+** **`advise(DONTNEED)`**|`io_uring`; `mmap`|Null `unsafe` im Kern, kompatibel mit Kernel 6.8-tegra, frei von `io_uring`-CVEs, schützt Jetson UMA. Kosten: ~10–15 % höherer Syscall-Anteil bei Extrem-IOPS.|Jetson-Thor-/Orin-Stresstest: `buff/cache`-Zuwachs durch Store <64 MiB bei 10 GB Compaction.|NVMe-Profiling belegt >40 % Syscall-CPU-Anteil als Flaschenhals (dann optionaler `io_uring`-Adapter in `contextra-sys`).|

### Rückverfolgbarkeitsmatrix (`[A: exakte Nummern aus Dok. 06, 08, 09 in Phase 0 abgleichen]`)

|**Anforderungs-Cluster**|**Konstruktive Lösung in AEGIS-KV**|**Verifikationsnachweis**|
|---|---|---|
|`RC-1`–`RC-4` (Crash-Konsistenz: Dir-`fsync`, `fsync`-Retry, Split-Root, Torn/Shorn Writes) `[A]`|Einheitlicher `SBK2_A/B`-Root + `MNF2` + `fsync(file)→rename→fsync(dir)` + `tail_sentinel` + `CRC32C` + `AEAD` + `PoisonedReadOnly`|`FaultSimFs` (100k Crash-Seeds), `Superblock.qnt`, Power-Cut-HIL|
|`RC-5`–`RC-8` (Ressourcen & Zeit: `ENOSPC`-Deadlock, Wanduhr, Compaction-Stall, Snapshot-Pinning) `[A]`|`RESERVE.pad` (64 MiB), `CommitSeq` + `ClockPort::monotonic_ms`, 1-Job-Rate-Limiter + Single-Flusher Group Commit, 30-s-Lease + Krypto-Sofortsperre|`FaultSimFs` (`ENOSPC` + Clock-Jump), `cgroup 128M`-Stresstest|
|`RC-9`–`RC-12` (Löschung & Sicherheit: Tombstone-Latenz, Ableitungsreste, Schlüssel-Reuse, RAM-Spitzen) `[A]`|FADE-Fristen + Early Tombstone Pruning + Provenienz-Kaskade + Einweg-KEK-Ratchet + deterministische 192-Bit-Nonces + 112-MiB-RAM-Caps|Kani-Proofs, `verify_erased`-Audit, `Ratchet.qnt`|
|`P-01`–`P-05` (Bitemporalität, Provenienz, Konsolidierung, Vergiftung, Modellwechsel) `[A]`|`BitemporalStamp`, `ProvenanceEnvelope`, DISCERN-Log + `DerivedFrom`, `quarantine_origin` + Rejected-Tombstones, `EmbeddingSpaceId` + Blue-Green-Migration|Integrationstests in `contextra-engine`, Poisoning- & Cutover-Tests|
|`P-06`–`P-10` (10 Mio. Skalierung, 128 MiB RAM, Flash-Wear, Jetson UMA, eMMC-Latenz) `[A]`|3,0–3,8× NAND-WA, IVF-RaBitQ-LIRE (12,1 MiB RAM), `FTS2` Block-Max MaxScore (4 MiB Anker), `advise(DONTNEED)`, `ContiguousCluster`-Modus|10-Mio.-Benchmark auf Orin/Thor & Cortex-A eMMC, TBW-Messung|
|`P-11`–`P-15` (Anytime-Deadline, Offline-Autonomie, Multi-Scope, Rollback-Schutz, 1-Person-Wartbarkeit) `[A]`|`ClockPort`-Deadline-Abbruch, zero network, `KeyScopeId`-DEKs + `ScopeCeiling`, TPM2/RPMB-`anti_rollback_counter`, ~12k LoC Safe Rust + Kani/Quint|Deadline-p99-Test, Rollback-Simulation, `tokei` + CI <25 min|
|`F-01`–`F-04`, `F-22` (Speicherstruktur anhänge-/löschlastig, zeitlich lokal) `[A]`|Sealed-WAL-as-VLog (Epoch-partitioniert, Zero-Rewrite-Seal & O(1)-Epoch-Drop) + selektives Key-LSM + FADE|WA-/SA-/Latenz-Benchmarks unter temporalem & zufälligem Löschmix|

### Phasenweiser Bauplan (1 Person + KI-Agenten, 20 Wochen)

1. **Phase 0 – Vorlagen-Abgleich & Vertragshärtung (Woche 1):** Eins-zu-eins-Abgleich gegen die Originaldokumente 01–10 (`RC-1..12`, `P-01..15`, `F-01..22`, Matrix-Gewichte, Ist-Messdaten Dok. 07); Aktivierung von `#![forbid(unsafe_code)]`, Clippy-Panic-Verboten, `cargo-audit` und `cargo-geiger`.
    
2. **Phase 1 – Ports,** **`FaultSimFs`****, Krypto & Formale Modelle (Wochen 2–4):** Implementierung `contextra-ports`, `contextra-sys` (POSIX + `flock` + `advise` + `KeyAnchorPort`), `FaultSimFs` (Shorn-Write, `errseq_t`, `ENOSPC`, Clock-Jump) und der drei Quint-Modelle; Kani-Verifikation aller sechs Binär-Codecs sowie der Safe-CRC32C-Routine (inkl. ARM64-Durchsatzmessung).
    
3. **Phase 2 – Kern-Engine** **`VLG2`** **+** **`KSM2`** **+** **`SBK2`****/****`MNF2`** **(Wochen 5–9):** Single-Flusher Group Commit, Zero-Rewrite WAL-Sealing, 4-stufiger Key-LSM mit partitionierten Ribbon-Filtern, S3-FIFO-36-MiB-Block-Cache, MVCC-Leases, `RESERVE.pad`-`ENOSPC`-Schutz und 100k-Seed-Crash-Simulation.
    
4. **Phase 3 – KEK-Ratchet,** **`CTKV`** **& FADE-Löschkern (Wochen 10–12):** Zwei-Phasen-`KeyAnchorPort`, `CTKV_A/B`, Provenienz-Rückwärtsindex, `erase_scope`/`erase_cascade`/`quarantine_origin`, FADE-Scheduler sowie `verify_erased`/`doctor` inkl. realer ARM64-Ratchet-Latenzmessung.
    
5. **Phase 4 – Disk-Indizes** **`VEC2`** **(IVF-RaBitQ-LIRE) &** **`FTS2`** **(BM25) (Wochen 13–16):** Anbindung des bestehenden deutschen `contextra-text`-Analyzers auf `FTS2`; Implementierung 1-Bit-RaBitQ + 4/8-Bit-Fast-Rotational-SQ (inkl. unabhängiger ARM64-Kodier- und Recall-Messung), LIRE-Split/Merge, eMMC-Contiguous vs. NVMe-Split-Profil und Blue-Green-Modellmigration.
    
6. **Phase 5 – 10-Mio.-/128-MiB-Abnahme & Hardware-Power-Cut-Tests (Wochen 17–20):** Last-, RSS- und Recall-Abnahme auf `x86_64`-NVMe, Jetson Orin/Thor (UMA-Drucktest) und Cortex-A eMMC sowie 1.000 physische Stromausfall-Zyklen.
    

### Ankündigung für eine Folgerunde (nach Bereitstellung der Dokumente 01–10)

Sobald die Originaldokumente **01 bis 10** bereitgestellt werden, umfasst die gezielte Folgerunde exakt vier eng abgegrenzte Aufgaben: (1) exakte Umschlüsselung der Annahmen `A-01..A-05` auf die wörtlichen IDs von `RC-1..RC-12`, `P-01..P-15`, `F-01..F-22` und die Gewichtungsmatrix aus Datei 10; (2) Kalibrierung der 256-B-Inline-Schwelle und der WA-/SA-Rechnung gegen das reale Nutzdaten-Histogramm aus Datei 07; (3) Spezifikation einer optionalen Migrationsbrücke von `MFW5`/`CSG2` auf `VLG2`/`KSM2` (sofern Bestandskunden-Migration gewünscht ist); sowie (4) vollständige Ausformulierung der ausführbaren Quint-Modelle (`Superblock.qnt`, `Ratchet.qnt`, `FadeMvcc.qnt`) als direkt lauffähige CI-Artefakte.