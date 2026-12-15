# Markt-, Wettbewerbs-, Hardware- und Go-to-Market-Analyse für Contextra (Stand Ende 2026)

Contextra adressiert Ende 2026 eine bislang unbesetzte technische Schnittmenge zwischen eingebetteten Datenbanken (`SQLite`, `DuckDB`), Edge-Vektor-Engines (`Qdrant Edge`, `LanceDB`) und Agent-Memory-Frameworks (`Mem0`, `Zep/Graphiti`, `Letta`, `Cognee`): Keine der produktiven Alternativen kombiniert stromausfallsichere Single-Engine-Persistenz ohne `mmap`-Default, `ENOSPC`-Notbetrieb mit Platzreserve, NTP-unabhängige monotone Ereignisordnung und einen byteweise überprüfbaren DSGVO-Löschbeleg (`verify-erased`) in einer speicherbudgetierten Rust-/C-ABI-Bibliothek. Der gefährlichste direkte Wettbewerber im Physical-AI-Segment ist das seit Mitte 2026 in öffentlicher Beta befindliche **`Qdrant Edge`** (Apache-2.0, Rust/Python, ~11 MB Install-Footprint), das jedoch bei `mmap`-basierten Schreibpfaden unter `ENOSPC`, deterministischen L1-Zeitbudgets, fehlender C-ABI, fehlender lokaler At-Rest-Verschlüsselung und verzögerter physischer Löschung strukturelle Lücken aufweist.

  

Für Positionierung und Vertrieb ist eine strikte Trennung zwischen **Code-Ist** und **Zielarchitektur (Soll)** zwingend: Am Stand `HEAD a0a5e3b4a` (15.12.2026) liegen sämtliche Physical-AI-Kernfunktionen (`search_within`, `try_observe`, `CLOCK_BOOTTIME`, `erase_source`, `contextra-ffi`) noch im Zielumfang von **Release 1.1**; vor **Release 1.0** müssen zudem der produktive SSTable-Lesepfad von `mmap` auf `pread` umgestellt (`B-501`), der P0-Datenverlustfehler bei nebenläufigem `upsert`/`erase` geschlossen (`B-706`), die Tokio-Executor-Blockierung behoben (`B-704`) sowie reale Messungen auf `x86_64` (R1) und ARM64 (R2) nachgeliefert werden. Regulatorisch entsteht der stärkste Kaufdruck in DACH bereits unmittelbar Ende 2026 und im Q1 2027: Die 24h-Meldepflicht des Cyber Resilience Act (CRA) gilt seit 11. September 2026, die EU-Maschinenverordnung (EU) 2023/1230 greift ab **20. Januar 2027** ohne Aufschub, DIN 66398 wurde im September 2025 durch **DIN EN ISO/IEC 27555:2025-09** ersetzt, und im deutschen Mittelstand treiben § 203 StGB sowie die MCP-Sicherheitsvorfälle 2026 die Nachfrage nach lokalen Fail-Closed-Servern.

  

---

## Aufgabe A: Wettbewerbs- und Technologievergleich auf Edge-Hardware

### Vergleichsmatrix: Lokales Langzeitgedächtnis & Hybrid-Retrieval (Stand Ende 2026)

Die Matrix trennt ausdrücklich zwischen öffentlich belegten Fakten (`[Belegt]`) und Contextras dokumentiertem Entwicklungs- bzw. Zielstand (`[Code-Ist]` / `[Ziel 1.0/1.1]`).

  

|**System / Stack**|**(1) Power-Loss-Durability & Verhalten bei `ENOSPC` / eMMC-Fehlern**|**(2) RAM-Footprint & `mmap`-Risiken auf ARM64**|**(3) Deterministische Zeitbudgets / Anytime-Suche (L1 ≤ 20 ms)**|**(4) Offline-Zeitordnung ohne NTP-Uhr**|**(5) Physisch verifizierbare DSGVO-Löschung & Krypto**|**(6) Lizenzmodell (Stand 2026)**|
|---|---|---|---|---|---|---|
|**Contextra** _(Ziel 1.0 / 1.1)_|**1.0 Ziel:** `MFW5`-WAL mit `prev_tag`-Verkettung & optionaler AEAD-Verschlüsselung (Byte-Offset-Crash-Matrix); `ENOSPC`-Notbetrieb (`ReadOnlyDegraded`) mit 128-MiB-Reserve für Reads & `erase`. _(Code-Ist:_ _`B-706`_ _& CI-Vollmatrix vor 1.0 offen)_|**1.0 Ziel:** `pread` + budgetierter SIEVE-Block-Cache als Default (kein `mmap`-Default ⇒ kein `SIGBUS`). Ziel ≤ 512 MiB / Pflicht ≤ 1 GiB (100k × 384d). _(Code-Ist: SSTables noch_ _`mmap`_ _vor_ _`B-501`__; ARM64 SQ8 noch ohne NEON)_|**1.1 Ziel:** `search_within`/`recall_within` mit harter monotoner Frist, getrennten L1- (≤ 20 ms Text) & L2-Permits (≤ 500 ms Hybrid), `deadline_hit=true` = „unbekannt“; `try_observe` ≤ 100 µs (8 MiB Reserve).|**1.1 Ziel:** Nativ über `CLOCK_BOOTTIME` + `boot_id` (`TimeIndex`, 24 B/Eintrag); Wanduhr ordnet nie.|**1.0 Verifiziert (CLI):** Mehrstufig bis `Purged` (WAL, MemTables, SSTables, Text-/Vektorsegmente) + byteweiser Scan (`verify-erased`, Exit 0/7); AES-256-GCM-SIV + `KeyProvider`/TPM2. Dokumentierte Garantiegrenze (`D-101`).|**Ziel vor 1.0:** Dual-License AGPLv3 + kommerzielle OEM-Lizenz + kostenlose Pilot-Eval. _(Code-Ist: noch MIT OR Apache-2.0)_|
|**SQLite + FTS5 +** **`sqlite-vec`**|**Belegt:** Crash-sicher im WAL-Modus (`synchronous=FULL`), aber `*-shm` nutzt `mmap` (`SIGBUS` bei ENOSPC/Truncate); kein ENOSPC-Notbetrieb; `VACUUM` braucht ~2× freien Plattenplatz. Laut Tracker `stack.watch` 29 gemeldete CVEs 2026 (inkl. NVD-gelistetem FTS5-OOB-Read CVE-2026-11822 & WAL-Info-Disclosure CVE-2026-119375).|**Belegt:** DB-`mmap_size=0` Default, geringes Grund-RAM; `sqlite-vec` nutzt Brute-Force-Scan (laut EdgeVDB-Paper rund zwei Größenordnungen langsamer als in-memory HNSW); Single-Writer-Sperre.|**Belegt:** Kein Anytime-Budget; `busy_timeout` begrenzt nur Lock-Wartezeit. Grober Abbruch nur via `sqlite3_interrupt()` / `progress_handler` (wirft Fehler, keine Teilresultate).|**Belegt:** Keine native Boot-Clock-Ordnung; Anwendungen nutzen Wanduhr/RowID.|**Belegt:** `DELETE` lässt Daten in `freelist` & `-wal` (Forensik-Tools wie Belkasoft/Sherlock extrahieren Reste; Sherlock-Blog nennt 60–80 % Rekonstruktion bei Browser-DBs); `secure_delete` default aus, greift nicht im WAL bis Truncate-Checkpoint; keine native Krypto (SQLCipher/SEE nötig).|SQLite: Public Domain (SEE $2.000); `sqlite-vec`: MIT / Apache-2.0.|
|**`libSQL`** **/** **`Turso Database`** _(embedded Rust)_|**Belegt:** `libSQL` erbt SQLite-Modell (Single-Writer); Rust-Rewrite `Turso DB` (`v0.8.0-pre.11` Sept. 2026) noch vor 1.0 mit experimentellen Features; kein ENOSPC-Reserve-Modus.|**Belegt:** Kompakter Embedded-Footprint; `libSQL` hat DiskANN-Index (Beta, geringer RAM-Bedarf), Portierung in `Turso DB` noch offen (Issue #832).|**Belegt:** Keine Anytime-Deadlines oder L1/L2-Permit-Isolation; `BEGIN CONCURRENT` (MVCC) in Turso im Aufbau.|**Belegt:** Keine native `CLOCK_BOOTTIME`-Ordnung.|**Belegt:** `Turso DB` bietet Seitenverschlüsselung (AEGIS-256 / AES-256-GCM; laut Hersteller-Benchmark ~6 % Read- / ~14 % Write-Overhead), aber `--experimental-encryption`, Key-Rotation noch „Coming Soon“; kein `verify-erased`.|MIT (`libSQL` & `Turso DB`); Cloud proprietär (Übernahme durch Supabase laut Berichten Okt. 2026 angekündigt).|
|**`LanceDB`** **(Embedded)**|**Belegt:** Unveränderliche Arrow/Lance-Fragmente; kein Transaktions-WAL im Embedded-Default; Reste abgebrochener Writes bleiben 7 Tage liegen (`delete_unverified=True` korruptionsgefährlich bei Nebenläufigkeit); kein ENOSPC-Notbetrieb.|**Belegt:** Lokales `object_store` (optional `file+uring`), cached Indizes/Metadaten im RAM; neue Zeilen bleiben unindiziert bis manuelles `optimize()` (Scan-Latenzspitzen).|**Belegt:** Keine harten Fristen/Anytime-Suche; Query-Time-Präzisionsregler (z. B. RaBitQ) und `.fast_search()` (überspringt unindizierte Zeilen).|**Belegt:** Keine Boot-Clock-Ordnung.|**Belegt:** `delete()` schreibt nur Deletion-Marker; Altversionen bleiben standardmäßig 7 Tage auf Disk. Erst `optimize(cleanup_older_than=0)` entfernt Dateien (kann laufende Reader mit `NotFound` brechen, Issue #6607); lokal unverschlüsselt.|Apache-2.0 (Embedded Core); LanceDB Enterprise proprietär.|
|**`DuckDB`** **+** **`vss`** **+** **`fts`**|**Belegt:** **Produktions-Blocker:** `vss`-HNSW-Persistenz (`hnsw_enable_experimental_persistence`) ohne WAL-Recovery; Crash kann Index korrumpieren (DuckDB-Team rät von Produktion ab).|**Belegt:** OLAP-Design (optimal 1–4 GB/Thread, Default `memory_limit=80 %` RAM); HNSW lebt **außerhalb des Buffer-Managers** (nur `FLOAT32`, kein INT8/SQ8, OOM-Gefahr auf Jetson).|**Belegt:** Kein Anytime-Retrieval; nur harter Verbindungsabbruch über `con.interrupt()` (`InterruptException`).|**Belegt:** Keine Boot-Clock-Ordnung.|**Belegt:** Single-File gibt Platz kaum frei; `VACUUM` entfernt laut Doku keine Deletes und gibt keinen Speicher frei; keine native At-Rest-Verschlüsselung im Core; kein deutscher Komposita-Splitter.|MIT (DuckDB Foundation); MotherDuck Cloud kommerziell (DuckLabs seit Sept. 2026 bei AWS).|
|**`Tantivy`** **+** **`USearch`** _(DIY-Rust-Stack)_|**Belegt:** **Keine gemeinsame Commit-/WAL-Grenze** zwischen Text und Vektor. Tantivy: atomares `meta.json`, aber unbegrenzte Merge-Threads bei Kleinst-Commits (OOM-Issue #677) und Lock-Fehler auf Read-Only-FS (#557). USearch ohne eigenen WAL.|**Belegt:** Beide setzen für Disk-Serving auf `mmap` (`MmapDirectory` / `view`) ⇒ `SIGBUS`-Risiko bei eMMC-Fehlern und ungezähltes Page-Cache-RSS auf ARM64.|**Belegt:** Keine koordinierte Deadline oder L1/L2-Isolation über beide Engines.|**Belegt:** Vollständiger Eigenbau nötig.|**Belegt:** Tantivy nutzt unveränderliche Segmente + `.del`-Bitsets bis Merge; USearch gibt RAM/Slots nach `remove()` + `compact()` nicht frei (Issue #726, Okt. 2026: 178 MiB bleiben nach 90 % Löschung belegt). Keine Verschlüsselung.|Tantivy: permissives OSS (Quickwit seit Jan. 2025 Apache-2.0); USearch: Apache-2.0.|
|**`Qdrant`** **(Server &** **`qdrant-edge`** **Beta 2026)**|**Belegt:** WAL aktiv (`qdrant-edge` Default 32 MiB pre-allocated). **Kritischer Bug im Qdrant-Core (v1.20.0, Issue #11315):** `ENOSPC` bei Sparse-`mmap`-Gridstore führt zu lautlosem **`SIGBUS`** **(Exit 135)** ohne Log-Fehler.|**Belegt:** `qdrant-edge` ~11 MB Install-Footprint, in-process, kein Hintergrund-Optimizer (HNSW erst nach synchron blockierendem `optimize()`). ARM64-`jemalloc`-Page-Size-Probleme gemeldet (#5952); stark `mmap`-basiert.|**Belegt:** Nur grobe Sekunden-Timeouts (Server min. 1 s, #5463), Abbruch liefert Fehler statt strukturierter L1 ≤ 20 ms Degradation; keine L1/L2-Permit-Trennung.|**Belegt:** Keine native `CLOCK_BOOTTIME`-Ordnung.|**Belegt:** Löschen setzt nur Marker; physische Bereinigung erst über Optimizer-Schwellen (z. B. `deleted_threshold = 0,2`) oder manuelles `optimize()`; 1 geschlossener WAL bleibt default erhalten (`retain_closed=1`). At-Rest-Krypto nur in Cloud (BYOK nur Premium).|Apache-2.0 (`qdrant` & `qdrant-edge`); Cloud / Private Cloud kommerziell.|
|**`Oxigraph`** **/** **`CozoDB`**|**Belegt:** Beide nutzen RocksDB (C++, Clang nötig); **CozoDB ist seit Dez. 2024 verwaist/abandoned** (inkl. offenem Datenkorruptions-Bug #312). Oxigraph ohne ENOSPC-Notbetrieb.|**Belegt:** RocksDB default `allow_mmap_reads=false`, aber C++-Dependency & Tuning-Komplexität; Oxigraph hat weder Vektoren noch BM25 (RDF/SPARQL-„Hobbyprojekt“).|**Belegt:** Keine Anytime-Zeitbudgets; Oxigraph-SPARQL-Evaluator laut Doku unoptimiert.|**Belegt:** CozoDB-Zeitstempel-Bug (#312: Silent Coercion auf 1970); keine Boot-Clock-Ordnung.|**Belegt:** RocksDB entfernt Tombstones erst verzögert über Compaction; keine integrierte Verschlüsselung oder Löschverifikation.|Oxigraph: MIT / Apache-2.0; CozoDB: MPL-2.0 (abandoned).|
|**Agent-Memory-Layer (****`Mem0`****,** **`Zep/Graphiti`****,** **`Letta`****,** **`Cognee`****)**|**Belegt:** Keine Storage-Engines, sondern Python-Orchestrierung über externe DBs (Qdrant/SQLite, Neo4j/FalkorDB, Postgres oder 3 Stores parallel bei Cognee: SQLite + LanceDB + Kuzu). Keine atomare Power-Loss-Grenze über Teil-Stores.|**Belegt:** Hoher Python-/Container-/DB-RAM-Bedarf; nicht für 8–16-GB-Edge-ARM64 ohne Server-Overhead gebaut. Keine C-ABI für ROS 2.|**Belegt:** **Ungeeignet für L1 ≤ 20 ms:** `Mem0` und `Cognee` rufen beim Ingest LLMs auf (Sekunden-Latenz). Keine deterministischen Zeitbudgets.|**Belegt:** Bi-temporale Modellierung bei Zep/Graphiti nutzt Wanduhr (`valid_at`/`invalid_at`), bricht bei Offline-Uhrsprüngen.|**Belegt (ForgetEval-Adv 2026):** Massive Lösch-Leaks: **Graphiti 4,4–7,0 %**, **Letta 52,7 %** Löschwirksamkeit; Mem0 OSS v3 strich Graph-Store & lokalen MCP-Server (Juli 2026) + 2 kritische CVEs Q2 2026 (laut `llms3.com`).|OSS-Cores Apache-2.0; Enterprise-Features (Graph, Audit, On-Prem) bei Mem0/Zep hinter Custom-Tiers.|

### Speicher-Realitätscheck: Contextras RAM-Budget auf Edge-Hardware

Eine direkte Bottom-up-Kalkulation anhand der Datenstrukturen in `contextra-vector` (`FlatIndex::Page` und `HnswIndex`) sowie der Zielspezifikation für **100.000 Chunks × 384 Dimensionen** zeigt die realen Speichermargen auf eingebetteter Hardware.

  

Die Arithmetik auf Code-Basis (`[Belegt: Code-Struktur]` + `[Schätzung: Text/Cache]`) zeigt, dass Contextra das Release-1.0-Ziel von ≤ 512 MiB bei 384 Dimensionen mit rund 313 MiB rechnerisch klar unterschreitet. Gleichzeitig offenbart die Aufschlüsselung einen wesentlichen Optimierungshebel: Da `FlatIndex::Page` im Ist-Stand sowohl `codes: Vec<u8>` (36,62 MiB) als auch `raw: Vec<f32>` (146,48 MiB) parallel im Arbeitsspeicher hält, würde ein Umstieg auf 1.536-dimensionale Embeddings allein für Rohvektoren ~586 MiB belegen und die 512-MiB-Marke reißen. Ein rein SQ8-residenter Pfad mit `pread`-Rescoring von Disk halbiert den gesamten RSS-Bedarf auf ~166 MiB.

  

### Die 3 stärksten technischen Alleinstellungsmerkmale (USPs) von Contextra

1. **Einheitliche,** **`SIGBUS`****-freie Ausfallsicherheit für Edge-Flash (****`MFW5`** **+** **`pread`****/SIEVE + 128-MiB-****`ENOSPC`****-Reserve):** Während Qdrant v1.20 bei voller Festplatte durch Sparse-`mmap`-Schreibvorgänge lautlos mit `SIGBUS` (Exit 135) beendet wird, DuckDB-VSS bei Stromausfall mangels WAL-Recovery Indexkorruption riskiert und Tantivy + USearch keine gemeinsame Transaktionsgrenze besitzen, kombiniert Contextra einen einzigen atomaren `MFW5`-WAL (`prev_tag`-Verkettung + AEAD) mit einem `pread`-Lesepfad ohne `mmap`-Default und einer reservierten 128-MiB-Notfalldatei (`ReadOnlyDegraded`), damit Lesen und DSGVO-Löschen auch bei 100 % ausgelastetem eMMC funktionsfähig bleiben.
    
2. **Ende-zu-Ende verifizierbare physische Löschung (****`Purged`** **+** **`verify-erased`****) statt Soft-Delete-Illusion:** Gängige Agent-Memory-Systeme fallen im unabhängigen _ForgetEval-Adv_-Benchmark (2026) weitgehend durch (Graphiti 4,4–7,0 %, Letta 52,7 %), LanceDB belässt gelöschte Zeilen standardmäßig 7 Tage in Altversionen, SQLite behält Reste in `freelist`/WAL und USearch gibt Speicher nach `compact()` nicht frei. Contextra entfernt Daten physisch über alle eigenen Schichten (WAL, MemTables, SSTables, Text- und Vektorsegmente), meldet bei Fehlschlag explizit `Degraded`/`DurabilityOutcomeUnknown` und liefert einen maschinenlesbaren Byte-Scan (`verify-erased`) inklusive AES-256-GCM-SIV und unbeaufsichtigtem TPM2/`systemd-creds`-Start.
    
3. **Physical-AI-Zeit-/Budget-Vertrag (Release 1.1) plus produktionsreife deutsche Volltextsuche:** Getrennte `SearchLimiter`-Permits für L1-Schnellabruf (≤ 20 ms Text) und L2-Hybridsuche (≤ 500 ms) mit kooperativem Abbruch (`deadline_hit = true` = „unbekannt“ statt falscher Leermenge), eine nicht-blockierende Prioritäts-Warteschlange (`try_observe` P0–P3, 8 MiB Reserve, entkoppelt von langsamen Embeddern) und eine NTP-freie Ereignisordnung über `CLOCK_BOOTTIME` + `boot_id` adressieren dokumentierte Robotik-Ausfallmuster. Im DACH-B2B-Segment bietet die integrierte deutsche Komposita-Zerlegung mit optionalen `legal`/`medical`-Fachwortschätzen zudem eine Qualität, die SQLite FTS5, DuckDB FTS und Qdrant nativ nicht erreichen.
    

### Die 3 größten technischen Einwände von CTOs

1. **Offene Gate-A-Mängel vor 1.0 und fehlende ARM64-Messwerte:** Ein prüfender CTO erkennt in `SPEC.md` vier harte Lücken am aktuellen `HEAD`: Weder die R1- (`x86_64`) noch R2-Benchmarks (`aarch64`/Jetson) sind bisher gemessen; `B-706` (Datenverlust bei parallelem `upsert`/`erase`), `B-501` (`mmap` bei SSTables noch aktiv) und `B-704` (Tokio-Executor-Blockierung) müssen vor 1.0 behoben werden; in `contextra-simd` fehlen NEON-Kernels für `u8`/SQ8 (ARM64 nutzt dort noch den skalaren Pfad); und sämtliche Physical-AI-Schnittstellen inklusive `contextra-ffi` erscheinen erst in **Release 1.1**.
    
2. **Custom-LSM-Risiko und fehlender Flotten-Sync gegenüber** **`Qdrant Edge`** **und** **`Turso`****:** Eine eigenentwickelte Persistenzschicht (`STORE_FORMAT = 8`) eines Einzelentwicklers trägt für Einkäufer ein höheres Korruptions- und Wartungsrisiko als SQLite oder das breit finanzierte Qdrant-Ökosystem. Zudem liefern `Qdrant Edge` (Partial-Snapshot-Sync zu Qdrant Cloud/Server zum Auslagern schwerer HNSW-Builds) und `Turso` (Embedded Replicas) bereits fertige Edge-to-Cloud-Synchronisation, während Contextra bewusst als lokaler Einzelknoten ohne Sync-Layer konzipiert ist.
    
3. **Kein SQL/Graph im Standardbuild und AGPLv3-Reibung im PoC:** Viele Teams erwarten relationale SQL-Abfragen (SQLite/DuckDB) oder Graph-Traversierung (`contextra-graph` ist für 1.0/1.1 _deferred_). Gleichzeitig erzeugt der geplante Lizenzwechsel von `MIT OR Apache-2.0` auf **AGPLv3** bei VC-finanzierten Startups sofortige Rechtsprüfungen, weil direkte Wettbewerber (`Qdrant Edge`, `LanceDB`, `DuckDB`, `Turso`) unter Apache-2.0 oder MIT stehen — diese Reibung lässt sich nur über eine unbürokratische, kostenlose Evaluierungslizenz (`D-195`) auffangen.
    

---

## Aufgabe B: Konkrete Zielgruppen- und Startup-Analyse (Robotik & Physical AI)

### 1. Zielunternehmen: 24 reale Robotik- und Physical-AI-Startups (2024–2026)

Die folgende Übersicht erfasst 24 belegte Unternehmen aus DACH, Europa und Nordamerika (Schwerpunkt Seed bis Series B; ausgewählte Series-C-/M&A-Referenzen sind zur Markteinordnung markiert).

  

|**#**|**Unternehmen (Standort)**|**Segment**|**Phase & belegte Finanzierung (2024–2026)**|**Produkt / On-Device-AI- & Memory-Kontext**|**Quellen**|
|---|---|---|---|---|---|
|1|**Navel Robotics** (München, DE)|Klinik / Pflege|Seed (Series A in Vorbereitung; <$10M offen gelegt), TUM Venture Lab|Sozialer Pflegeroboter _Navel_ seit Jan. 2024 im Dauereinsatz in dt. Seniorenheimen; Dialog, Bewohnerpräferenzen, hoher Art.-9-DSGVO-Druck.||
|2|**Devanthro** (Garching/München, DE)|Klinik / Pflege|Early Stage, TUM Venture Lab Robotics/AI|24/7-Home-Care-Roboter-Avatare; nutzt NVIDIA Jetson + ROS; hochsensible Daten im häuslichen Pflegeumfeld.||
|3|**Reactive Robotics** (München, DE)|Klinik / Pflege|Growth (Bayern-Kapital-Portfolio)|Robotische Assistenzsysteme für die Patientenmobilisierung in der Klinik/Pflege; strenge Klinik-IT- und Datenschutzanforderungen.||
|4|**Akara Robotics** (Dublin, IE)|Klinik / Pflege|Seed / EIC Accelerator (Trinity-College-Spin-off)|Autonome Krankenhaus-Desinfektions- und Assistenzroboter (_Violet_); lokale Raum- und Einsatzhistorie im Klinikbetrieb.||
|5|**Enchanted Tools** (Paris, FR)|Klinik / Service|Seed ($17,2M; Restrukturierung 2025; MassRobotics Cohort 5 2026)|Soziale Service-Humanoide _Mirokai_ in französischen Klinik-Piloten (BPI/ANR SOLAR-Nav mit Inria Lyon).||
|6|**Diligent Robotics** (Austin, US)|Klinik / Pflege|$67M+ bis Series B/Growth _(Jan. 2026 von Serve Robotics für $29M übernommen)_|_Moxi / Moxi 2.0_ (>1,25 Mio. Klinik-Lieferungen, 10× Onboard-Compute, World Model); blurrt Gesichter und Patientennamen auf Whiteboards.||
|7|**Inception Robotics** (College Park, US)|Klinik / Pflege|Early Stage (MassRobotics Healthcare Catalyst Cohort 5 2026)|_MedSort_ autonome Krankenhaus-Apothekenroboter zur Sortierung retournierter Medikamente.||
|8|**Theseus Robotics** (Zürich, CH)|Retail / Supermarkt|Pre-Seed / YC (€455k, Nov. 2026)|_Theo_ Regalauffüll- und Picking-Roboter; erste US-/EU-Supermarkt-Deployments Nov. 2026, DACH-Piloten für Q1 2027 geplant.||
|9|**Coalescent Mobile Robotics** (Odense, DK)|Retail / Supermarkt|Seed (Odense Robotics Hub Alumni)|Mobile Retail-AMRs im Supermarkteinsatz (Salling Group, Bilka DK; Expansion UK/FR); dynamisches Filial-Weltwissen.||
|10|**MetraLabs** (Ilmenau, DE)|Retail / Service|Etablierter Mittelstand / Tech-OEM|Inventurroboter _TORY_ & Service-Plattformen (_SCITOS_, _Morphia_); Kooperation mit Scandit sowie LLM-Multi-Agenten-Forschung.||
|11|**Simbe Robotics** (Burlingame, US)|Retail / Supermarkt|Series C ($104M total, Okt. 2024)|_Tally_ autonomer Regal-Audit-Roboter mit Onboard-Kameras und Filial-Inventarhistorie.||
|12|**Matic Robots** (Mountain View, US)|Haushaltsrobotik|Series B ($107M total, Juli 2025)|Privacy-First-Haushaltsroboter (>18.000 Haushalte); **NVIDIA Jetson Orin Nano 2**, löscht Gesten-/Kamerabilder sofort lokal (_Cues_).||
|13|**Sunday Robotics** (Mountain View, US)|Haushaltsrobotik|Series A ($35M Nov. 2025) → Series B ($165M bei $1,15 Mrd., März 2026)|Haushaltsroboter _Memo_ (ACT-1/ACT-2, ~50 Beta-Haushalte Ende 2026); langfristige Haushalts-, Objekt- und Routine-Erinnerung.||
|14|**Weave Robotics** (US)|Haushaltsrobotik|Seed|Dual-Arm-Haushaltsroboter _Isaac_, Kleinserien-Rollout in Privathaushalten 2025/2026.||
|15|**1X Technologies** (Palo Alto, US)|Haushaltsrobotik|Series B ($137M total inkl. $100M Series B Jan. 2024)|Haushalts-Humanoid _NEO_ auf **NVIDIA Jetson Thor**; intensive Datenschutzdebatte um Teleoperation und lokale Daten im Zuhause.||
|16|**Sereact** (Stuttgart, DE)|Lagerlogistik / Service|Series A (€25M Jan. 2025) → Series B (€93M / $110M April 2026)|Physical-AI-Software (_PickGPT_, _Cortex 2.0_, NVIDIA-basiert) für BMW, Daimler Truck, Otto Group; Feldstudien in Kliniken und Haushaltspläne.||
|17|**Filics** (München, DE)|Lagerlogistik|Series A (€13,5M / ~$15M, Juli 2025)|Doppelkufen-AMR _Filics Unit_ (Tests bei Bosch, DHL, Nagel Group); **offizieller Eclipse-Zenoh-Adopter (Rust)**.||
|18|**NODE Robotics** (Stuttgart, DE)|Lagerlogistik|Early / Growth (Momenta-Portfolio)|_NODE.OS_ autonome mobile Robotik-Software mit ROS-Enablement für industrielle AGVs/AMRs.||
|19|**Nomagic** (Europa)|Lagerlogistik|Series B ($44M)|Physical-AI-Picking-Roboter für E-Commerce-Fulfillment (u. a. s.Oliver, BestSecret).||
|20|**Sewts** (München, DE)|Service / Intralogistik|Series A (€7M, Bayern Kapital/HTGF)|Physical AI für deformierbare Textilien (_VELUM_ in Großwäschereien & Retouren-Prototyp mit Otto Group).||
|21|**Energy Robotics** (Darmstadt, DE)|Autonome Inspektion|€11,5M-Runde (Okt. 2025)|Hardware-agnostische KI-Inspektionssoftware für autonome Roboter und Drohnen in kritischer Infrastruktur.||
|22|**ANYbotics** (Zürich, CH)|Autonome Inspektion|Series B / Ext. ($153M total bis Sept. 2025)|Quadruped _ANYmal_ mit **NVIDIA Jetson GPU** Onboard-KI für Öl/Gas, Chemie, Energie; lange Offline-Inspektionen (>8 h/Mission).||
|23|**Ascento** (Zürich, CH)|Autonome Inspektion / Security|Pre-Seed ($4,3M) / US-Expansion (Okt. 2026)|_Ascento Guard_ autonome Sicherheits-Patrouillenroboter (Securitas, Industrie-/Pharma-Campus); datenschutzsensible Kamera-Patrouillen.||
|24|**Flexion Robotics** (Zürich, CH)|General / Service-Humanoide|Seed / Series A ($57M, gegr. 2025)|Hardware-agnostischer Autonomie-Stack _Reflect_ (Language-Guided Mission Control + VLA) für Humanoide.||

Ergänzende Marktsignale aus dem europäischen Ökosystem 2025/2026 bestätigen die Kapitaldichte im Segment: **NEURA Robotics** (Metzingen, €120M Series B Jan. 2025, Jetson Orin/Thor), **Voliro** (Zürich, $23M Series A Ext. Juni 2025, Drohnen-Inspektion), **Stateful Robotics** (EU, €4,1M, Inspektion & Care), **Collaborative Robotics / Cobot** (US, $140M Series B, Mayo Clinic, NVIDIA Isaac) sowie die strategischen Übernahmen von **Mimic Robotics** (Zürich, Dez. 2026 geschätzt ~$300M durch Black Forest Labs) und **RIVR / Swiss-Mile** (Zürich, März 2026 durch Amazon).

  

### 2. Hardware-Plattformen, Middleware, aktuelles Memory-Design und reale Feldprobleme

#### Hardware-Plattformen und der Unified-Memory-Engpass

Auf mobilen, batteriebetriebenen Robotern dominiert 2026 eindeutig die **NVIDIA-Jetson-ARM64-Plattform**. Die folgende Grafik stellt die Unified-RAM-Kapazitäten und maximalen Leistungsbudgets der 2025/2026 eingesetzten Jetson-Module gegenüber und zeigt, warum strenge RSS-Budgets für lokale Retrieval-Engines entscheidend sind.

  

Neben NVIDIA Jetson gewinnen **Qualcomm Dragonwing IQ9/IQ10** (IQ10 im Januar 2026 angekündigt, u. a. Figure in Kooperation für die nächste Compute-Generation; RB3 Gen 2 im kompakten IoT-/Drohnensegment) sowie **x86-Industrie-IPCs / Mini-PCs** (z. B. AMD Ryzen / Intel Core Ultra mit 32–64 GB DDR5 bei 45–65 W) dort Raum, wo Netzstrom oder große Batterien verfügbar sind (stationäre Pick-Zellen, große Lager-AMRs). Auf Jetson verschärft die Unified-Memory-Architektur den Speicherdruck: Ein Standard-Ubuntu-Desktop belegt bereits 800–1.600 MiB RAM; Visual SLAM plus TensorRT-Detektion beanspruchen 8–10 GB, ein lokales 2B–4B-Sprachmodell weitere 1,5–2 GB. Zudem zeigen Entwicklerberichte aus dem NVIDIA-Forum, dass häufige `cudaMalloc`-Allokationen bei Speicherfragmentierung auf Tegra bis zu 15× langsamer laufen als auf x86-dGPUs. Ein Retrieval-System mit unkontrolliertem `mmap`-Page-Cache verdrängt in dieser Architektur aktiv GPU-Puffer und provoziert OOM-Abbrüche.

  

#### Middleware-Standards 2026

Seit dem End-of-Life von ROS 1 Noetic (Mai 2025) dominieren **ROS 2 Humble** (Ubuntu 22.04 / JetPack 6.2.x in bestehenden Flotten) sowie **ROS 2 Jazzy / Kilted Kaiju** (Ubuntu 24.04 / JetPack 7.2). Der wichtigste Kommunikationswechsel ist **`rmw_zenoh`** (Tier-1-Middleware auf Basis des in Rust entwickelten Eclipse Zenoh), das DDS-Discovery-Probleme über WLAN und Flotten-Links beseitigt; im Mai 2026 kündigte ZettaScale mit **Hiroz** zudem einen reinen Rust-Stack über Zenoh an. Für KI-lastige VLM-Pipelines gewinnen **`dora-rs`** (Rust, Zero-Copy Apache Arrow über Zenoh SHM, laut Hersteller-Benchmark 10–17× schneller als ROS 2) und **`copper-rs`** (deterministische, Zero-Allocation-Rust-Runtime mit `RobotClock` und Anytime Computation) an Traktion.

  

#### Aktuelle Speicherpraxis und dokumentierte Feldprobleme

Die Datenhaltung auf mobilen Robotern zerfällt Ende 2026 in zwei getrennte Schichten. Rohdaten- und Telemetrie-Aufzeichnungen landen in **MCAP** (Standard-Format in `rosbag2` seit ROS 2 Iron/Jazzy, das SQLite `.db3` ablöste), `.rrd` (`Rerun`) oder `ReductStore` für nachgelagertes Debugging und Training. Semantisches Langzeitgedächtnis (VLM-Szenenbeschreibungen, Objektpositionen, Nutzerpräferenzen, Fehler-Episoden) wird hingegen typischerweise über eigene Python-ROS-2-Nodes zusammengebaut, die VLM-Captions und Pose-Metadaten in **Chroma, Qdrant, SQLite oder flache JSON-Dateien** schreiben (vgl. CTai LABS ROS-2-Referenzarchitektur, RoboMemory, RAEM).

  

Im realen Einsatz treten dabei drei dokumentierte Problemklassen auf (`[Belegt]`):

  

1. **Stromausfall, eMMC/NVMe-Verschleiß und** **`ENOSPC`****:** Abrupte Spannungsabfälle (Not-Aus, Akku-Ausfall) korrumpieren offene Schreibvorgänge auf eMMC/NVMe sowie `rosbag2`-`.db3`/`.mcap`-Enden; spezialisierte Werkzeuge wie `LibRobotBagFix`, `ros2bag_fixer` und `mcap recover` adressieren genau dieses Alltagsproblem. Bei Daueraufzeichnung auf Jetson AGX Orin lösen NVMe-I/O-Fehler `ext4`-Read-Only-Remounts aus, und unbegrenztes Logging füllt Laufwerke still bis `ENOSPC`.
    
2. **Offline-Uhrsprünge ohne Internet (Jetson-RTC-Falle):** NVIDIA L4T nutzt standardmäßig die interne `RTC1` **ohne externe Stützbatterie**, sodass Systemdatum und Uhrzeit nach jedem Kaltstart ohne NTP zurückspringen (dokumentiert für Orin NX/AGX sowie noch im August 2026 für **Jetson Thor**). Bei späterem NTP-Sync springt die Wanduhr abrupt; TF-Buffer (`detected jump back in time`) und wanduhrbasierte Episoden-Indizes werden inkonsistent. Contextras `CLOCK_BOOTTIME` + `boot_id` (`D-188`) trifft damit ein reales Hardware-Defizit.
    
3. **Datenschutz-Widerstand in Kliniken, Pflegeheimen und Haushalten:** Nach den öffentlich diskutierten Vorfällen — iRobot/Scale-AI-Leak privater Wohnungsfotos (2022), DJI-Romo-Cloud-Schwachstelle (Feb. 2026) und Kritik an Teleoperatoren bei 1X NEO (2026) — fordern Klinikbetreiber und Haushalte strikte lokale Verarbeitung. Diligent Robotics musste für Klinikverträge Gesichter und Patientennamen auf Whiteboards aktiv verpixeln, und Matic positioniert das sofortige lokale Löschen von Gestenbildern auf dem Jetson Orin Nano 2 als Differenzierungsmerkmal.
    

### 3. Rust-Affinität im Robotik-Ökosystem

Die produktive Rust-Adoption in der Robotik konzentriert sich 2025/2026 auf Middleware/Daten-Plumbing (`zenoh`, `dora-rs`, `rerun`, `kornia-rs`, `copper-rs`, `reductstore`) sowie ausgewählte Produktions-Flotten. Zu den belegten Robotik-Anwendern zählen **Filics** (München, offizieller Eclipse-Zenoh-Adopter), **Neobotix** (Zenoh-Adopter), **Pollen Robotics / Hugging Face** (Frankreich, Entwickler von `rustypot` und Zenoh-Ökosystem), **Tau Robotics** (dokumentierter Stack: `Python, PyTorch, Lance, dora-rs`), **Bonsai Robotics** (San Jose, sucht gezielt Entwickler für Produktions-Rust) und **AMP Robotics** (US, RustConf-Praxisbericht für Recycling-Roboter). Als starke Ökosystem-Multiplikatoren wirken **ZettaScale** (bei Paris, Zenoh & Hiroz in reinem Rust), **Rerun.io** (Stockholm, 83 % Rust), **ReductStore** (Rust Edge-Blob-Store, Zenoh-Adopter), **FLECS** (Zenoh-Adopter) und **`kornia-rs`** (Rust 3D-Vision + VLM).

  

`[Einschätzung]` Während Rust-native Teams (`Filics`, `Pollen/HF`, `dora-rs`-/`copper-rs`-Nutzer) das Crate `contextra` direkt integrieren können, baut die große Mehrheit der DACH-Robotik-Startups (`Navel`, `Theseus`, `NODE Robotics`, `Energy Robotics`, `Ascento`, `Sereact`) auf **ROS 2 C++ (****`rclcpp`****) und Python (****`rclpy`****)** — für diese Breite ist die stabile **C-ABI** **`contextra-ffi`** **(Release 1.1)** unverzichtbare Eintrittsvoraussetzung.

  

---

## Aufgabe C: Regulatorischer Druck (DSGVO, EU AI Act, MaschinenVO & CRA 2026/2027) als Kaufargument

### Regulatorische Konvergenz 2025–2028 und die empirische Lösch-Lücke

Obwohl der **Digital Omnibus on AI (Verordnung (EU) 2026/1744, in Kraft seit 27. Juli 2026)** die Hochrisiko-Fristen des EU AI Act verschoben hat (Anhang III auf den 2. Dezember 2027, Anhang I auf den 2. August 2028), bleibt der akute Handlungsdruck hoch: Drei verbindliche Regelwerke greifen bereits **2026** bzw. am **20. Januar 2027** ohne Aufschub — während bestehende Agent-Memory-Frameworks bei DSGVO Art. 17 empirisch scheitern.

  

### 1. Autonome und mobile Roboter in sensiblen Umgebungen

#### Personenbezug von Sensorik & Embeddings (DSGVO Art. 4 Nr. 1, Art. 6, Art. 9)

Kamerabilder, Stimmen und daraus erzeugte **Vektor-Embeddings** unterliegen regelmäßig der DSGVO. Die **EDPB Opinion 28/2024** (Dez. 2024) stellt klar, dass KI-Repräsentationen nicht pauschal als anonym gelten, solange Extraktion oder Rekonstruktion nicht mit allen vernünftigerweise nutzbaren Mitteln ausgeschlossen sind. Empirisch belegen _Vec2Text_-Inversionsangriffe (Morris et al., 92 % exakte Rekonstruktion bei 32-Token-Chunks) sowie ICLR-2026-Tests auf klinischen MIMIC-III-Daten (88 % Geschlecht, 70 % Krankheiten, 82 % Symptome aus ungeschützten Embeddings rekonstruiert), dass Vektordatenbanken schutzrechtlich wie Klartext behandelt werden müssen. In **Krankenhäusern und Pflegeheimen** greift für Gesundheitsdaten zudem das Verbot mit Erlaubnisvorbehalt nach **Art. 9 Abs. 1 DSGVO** (Ausnahmen primär über Art. 9 Abs. 2 lit. a Einwilligung oder lit. h i. V. m. § 22 BDSG unter Fachpersonal-Verantwortung). Das gemeinsame Merkblatt von **EDÖB und privatim (16. September 2026)** verschärft die Praxis in Spitälern und Pflegeheimen: Permanentes Streaming von Kamerabildern ist unzulässig, wenn eine lokale On-Device-Abstraktion denselben Zweck erfüllt. Im **Privathaushalt** schützt die Haushaltsausnahme (Art. 2 Abs. 2 lit. c DSGVO) ausschließlich den privaten Nutzer, niemals jedoch den Roboterhersteller bei Cloud-Verarbeitung.

  

#### Recht auf Löschung (Art. 17), Privacy by Design (Art. 25) & Verschlüsselung/TPM (Art. 32)

Über den Verweis auf den „Stand der Technik“ setzt **Art. 25 DSGVO** indirekt Herstellermaßstäbe: Was lokal am Sensor verarbeitet und sauber gelöscht werden kann, prägt die rechtliche Verhältnismäßigkeitsprüfung. Gegen physischen Diebstahl oder unbefugten Wartungszugriff bei mobilen Robotern verlangt **Art. 32 DSGVO** Verschlüsselung at-rest und Zugriffskontrolle — genau das erzwingt Contextras `Regulated`-Profil (`DurabilityMode::Synced`, `KeyProvider` via `systemd-creds`/TPM2, `SameDevicePolicy::Reject`, Verbot von `mmap`). Für **Art. 17 DSGVO** betonen der EDSA-CEF-2025-Abschlussbericht und der LfDI Baden-Württemberg (März 2026), dass bloßes Herausfiltern von Ausgaben keine Löschung ist und Verantwortliche die **tatsächliche Entfernung technisch überprüfen und nachweisen müssen**. Verschärfend bestätigte der BGH (VI ZR 365/22, 11.02.2025), dass bereits der Kontrollverlust über Daten einen ersatzfähigen Schaden nach Art. 82 DSGVO (indikative Größenordnung ~€100 pro Verstoß) begründen kann.

  

#### Zusammenspiel von EU-Maschinenverordnung, EU AI Act und Cyber Resilience Act (CRA)

Die **EU-Maschinenverordnung (EU) 2023/1230** gilt verbindlich ab **20. Januar 2027** und fordert in Anhang III (Abschnitte 1.1.9 und 1.2.1) Schutz gegen Daten-/Softwarekorruption, 5-jährige Protokollierung von Eingriffen in sicherheitsrelevante Software sowie 1-jährige Speicherung sicherheitsrelevanter Entscheidungsdaten (deutsches MaschinenDG: Bußgelder bis €100.000). Contextras harte Architekturabgrenzung („nie Teil von L0-Regelkreisen oder Sicherheitsfunktionen“) verhindert dabei, dass die Gedächtnis-Engine selbst eine Drittstellen-Zertifizierung triggert, liefert aber manipulationssichere Persistenz.

  

Im **EU AI Act (VO (EU) 2024/1689)** greift das Verbot der Emotionserkennung am Arbeitsplatz (Art. 5 Abs. 1 lit. f — relevant für Klinik- und Retail-Roboter im Beisein von Mitarbeitenden, flankiert von § 87 Abs. 1 Nr. 6 BetrVG) bereits seit 2. Februar 2025, die Transparenzpflichten (Art. 50) seit 2. August 2026. Für Hochrisiko-KI (Anhang III ab 2. Dezember 2027; Anhang I eingebettet ab 2. August 2028) schreiben **Art. 12, Art. 19 und Art. 26 Abs. 6** automatisches, manipulationssicheres Logging über mindestens **6 Monate** vor (Bußgelder nach Art. 99 Abs. 4 bis €15 Mio. / 3 % Umsatz), während Art. 5 Abs. 1 lit. e DSGVO parallele Speicherbegrenzung verlangt. Contextras Kombination aus `RetentionPin` (Schutz gegen automatisches Pruning, aber jederzeit aufhebbar durch explizites Art.-17-Löschen) und atomarem `erase_source` löst diesen normativen Zielkonflikt sauber auf.

  

Der **Cyber Resilience Act (VO (EU) 2024/2847)** bindet Roboterhersteller bereits seit **11. September 2026** an die 24h-Meldepflicht für aktiv ausgenutzte Schwachstellen — rückwirkend auch für Bestandsgeräte (Art. 14 i. V. m. Art. 69 Abs. 3). Ab **11. Dezember 2027** werden Security by Design, At-Rest-Verschlüsselung, maschinenlesbare SBOMs (SPDX/CycloneDX) und ≥ 5 Jahre Sicherheits-Support (Art. 13) CE-Pflicht (Bußgelder bis €15 Mio. / 2,5 % Umsatz). Contextras `cargo deny check` ohne Advisories und speichersichere Rust-Codebasis liefern hier ein unmittelbares Argument gegen C-Datenbanken mit hoher CVE-Frequenz.

  

### 2. Lokale B2B-KI-Systeme & MCP-Server im deutschen Mittelstand

|**Prüfpunkt (Kanzleien, Arztpraxen, Steuerberater, Industrie)**|**Warum Standard-Vektor-DBs & SQLite scheitern `[Belegt]`**|**Messbarer Mehrwert von Contextra (`contextra-mcp` + `verify-erased`)**|
|---|---|---|
|**Berufsgeheimnis (§ 203 StGB, § 43e BRAO, § 62a StBerG, § 50a WPO)**|Bei Cloud-KI/Vektor-SaaS reicht bereits die _Möglichkeit der Kenntnisnahme_ als Offenbarung; ein DSGVO-AVV genügt nicht (strafbewehrte Verpflichtungskette über alle Subunternehmer nötig, sonst Risiko bis 1 Jahr Freiheitsstrafe nach § 203 Abs. 4 StGB).|100 % lokaler Offline-Betrieb ohne Cloud-Zwang, Telemetrie oder Drittland-Subunternehmer; lokale AES-256-GCM-SIV-Verschlüsselung.|
|**DSFA (Art. 35 DSGVO) & DSK-Orientierungshilfe RAG (17. Okt. 2025)**|DSK fordert DSFA über _alle_ RAG-Komponenten inkl. Vektordatenbank, Mandantentrennung/ACL-Durchsetzung und Hard Delete von Chunk **und** Embedding (wegen Vec2Text-Inversionsrisiko). Standard-Vektor-DBs belassen gelöschte Vektoren oft in Segmenten oder Versionen.|Strenge Mandantentrennung (`TenantId`, separates Store-Verzeichnis für kryptografische Isolation), ACL-Vorfilterung vor Ranking, gekoppelte Löschung von Text, Metadaten und Vektoren.|
|**Löschkonzept nach DIN EN ISO/IEC 27555:2025-09** _(Nachfolger der Sept. 2025 zurückgezogenen DIN 66398)_|Die Norm verlangt eine risikobasierte Nachweisführung, dass gelöschte PII nicht mit realistischen forensischen Mitteln rekonstruierbar sind. SQLite belässt Reste in Freelist/WAL; DuckDB `VACUUM` löscht keine Deletes; LanceDB hält 7-Tage-Versionen.|Mehrstufiges `erase` bis `Purged` + CLI **`verify-erased --report`** (byteweiser Scan über aktive Dateien in `data_dir`, prüffähiger Bericht ohne Klartext, Exit 0 vs. 7) erfüllt die Rechenschaftspflicht nach Art. 5 Abs. 2 DSGVO.|
|**MCP-Sicherheit & Prompt Injection (Mittelstands-Audit 2026)**|Ein Branchenbeitrag der SIMO GmbH (Okt. 2026) beziffert überprivilegierte MCP-Deployments auf 86 %; Trend Micro fand im Feb. 2026 492 unauthentifizierte Public-IP-MCP-Server (38 % von 500+ ohne Auth); im Nov. 2026 erfolgte ein produktiver Einbruch bei Mittwald über MCP-Shell-Injection (56 kompromittierte Kundenprojekte).|Lokaler Stdio-Transport (kein offener Port), **Read-Only als Default** (`--allow-write`, `--allow-erase + confirm: true` explizit opt-in), Fail-Closed-Sandbox, kollisionsfreie `BLAKE3`-Inhaltsrahmung gegen Prompt Injection.|

**Zwingender Vorbehalt für Kundenkommunikation (****`[Code-Ist / Rechtliche Hygiene]`****):** Contextra zieht in `D-101` und `D-193` eine ehrliche Garantiegrenze: `verify-erased` verifiziert ausschließlich aktive Dateien in `data_dir`, nicht Dateisystem-Journals, CoW-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-Wear-Leveling oder externe Backups. Gerade diese dokumentierte Abgrenzung in Verbindung mit At-Rest-Verschlüsselung erhöht die Audit-Fähigkeit gegenüber deutschen Datenschutzbeauftragten, weil sie mit dem risikobasierten Maßstab der DIN EN ISO/IEC 27555:2025-09 übereinstimmt.

  

---

## Aufgabe D: Kommerzielle Validierung, Preisgestaltung & Go-to-Market für Solo-Gründer

### 1. Markt-Benchmarks und realistische Preismodelle

Der Vergleich realer Open-Core- und Dual-License-Infrastrukturprojekte (Stand 2025/2026) zeigt ein klares Muster: Rein permissive Embedded-Bibliotheken (`Redb`, `Tantivy`) erzielen für Einzelentwickler kaum direkte OEM-Lizenzerlöse, während **AGPLv3-Dual-Licensing** (`iText`, `Artifex`, `Ultralytics`) und **Compliance-/Verschlüsselungs-Editionen** (`SQLCipher`, `SQLite SEE`) stabile B2B-Einnahmen tragen.

  

|**Referenzprojekt**|**Lizenzmodell (2026)**|**Belegte kommerzielle Preise (2025/2026)**|**Strategische Lehre für Contextra**|
|---|---|---|---|
|**SQLCipher** (Zetetic)|BSD Community + Commercial / Enterprise|**$999 / App / Plattform / Jahr** (Self-Serve bis $50M Umsatz); Enterprise (SLA, FIPS 140-3) Custom.|Bewährter Einstiegspreisanker für B2B-ISVs; ohne Copyleft aber nur über Performance-/Support-Vorteile durchsetzbar.|
|**SQLite SEE** (Hwaci)|Public Domain Core + proprietäre Extension|**$2.000 einmalig** (Perpetual Source Code, unbegrenzte Distribution) bzw. **$3.500** inkl. 1 Jahr Support.|Hohe Akzeptanz für unkomplizierte Flat-Lizenzen ohne Stückzahl-Tracking; proprietärer Code behindert jedoch Sicherheits-Audits (Vorteil Contextra AGPLv3).|
|**iText / Artifex / Ultralytics**|**Dual-License AGPLv3 + Commercial OEM**|iText: **$10.000 – $210.000+/Jahr** (Ø **$45.000/Jahr** laut Vendr-Daten, zitiert von Wettbewerber IronPDF); Artifex: Per-Copy + Quartalsminimum oder Abo; Ultralytics Enterprise Custom.|Belegt hohe Zahlungsbereitschaft für AGPLv3-Freistellung in proprietären OEM-Produkten und Edge-/Robotik-Deployments.|
|**Foxglove** (Robotik-Daten)|SDK MIT; Plattform proprietär|Pro: **$20/Mo Basis + $42/Dev-Seat/Mo + $20/aktives Gerät/Mo** (ab 6. Gerät) + Usage (Modellrechnung von Wettbewerber ReductStore für 113 TB/Mo: ~$65,9k/Jahr).|Zeigt reale Robotik-Budgets, macht aber deutlich: €20/Gerät/Monat passt für eine volle Datenplattform, löst aber bei einem reinen Storage-Modul in großen Flotten Eigenentwicklung aus.|
|**Eclipse Zenoh / ZettaScale**|EPL-2.0 / Apache-2.0 + Commercial Edition|Custom Enterprise (Zero-Trust Security, QoS, Links Bonding, SLA-Support).|Offener Kern baut Standard-Status auf; regulierte Flotten zahlen für Security, Compliance und Support.|
|**Rerun.io / DuckDB / SurrealDB**|MIT/Apache (`Rerun`, `DuckDB`) bzw. BSL 1.1 (`SurrealDB`, kein OSI-OSS)|MotherDuck Business: **$250/Org/Mo + Usage**; SurrealDB Earth Pro **$15/Mo**, Cloud ab **$0,021/Node-Std.**, Enterprise Custom; Rerun Hub Design-Partner.|Cloud-Plattform-Upsell erfordert hohes VC-Kapital (Rerun $20M, MotherDuck) — für Solo-Gründer ist OEM-Lizenzierung deutlich kapitaleffizienter.|
|**Tantivy / Quickwit & Redb**|Permissives OSS (`Quickwit` seit Jan. 2025 Apache-2.0; `Redb` MIT/Apache-2.0)|Keine eigenständige OEM-Lizenz; Quickwit im Jan. 2025 von Datadog übernommen; `Redb` rein Community-getragen (u. a. in `dora-rs`).|Warnsignal gegen rein permissive Kernlizenzen ohne Cloud-Backend: hohe Adoption, aber kein direkter OEM-Cashflow.|

#### Abgeleitete Preisempfehlung für Contextra (`[Einschätzung / Prognose]`)

Reine Stückzahl-Modelle scheitern an beiden Flanken: Bei einem Seed-Startup mit 5 Pilotrobotern liefern €35/Roboter/Jahr kaum Einnahmen (€175/Jahr), während €20/Roboter/Monat bei 500 Robotern (€120.000/Jahr) für eine eingebettete Bibliothek sofort einen Build-vs.-Buy-Wechsel triggern. Für Seed- bis Series-B-Startups und DACH-B2B-ISVs empfiehlt sich daher eine **gedeckelte Flotten-Flatrate (Capped Fleet License)** mit klarer AGPLv3-Freistellung.

  

Die daraus abgeleitete Preisstaffel (`[Prognose]`): Eine kostenlose **Startup- & Pilot-Evaluierungslizenz** (€0 für 90–180 Tage, max. 5 Roboter oder 1 interner Test-Server, keine Produktionsauslieferung, ohne AGPLv3-Infektion) senkt die Einstiegsschwelle auf Null. Darauf folgt ein **bezahlter Integrations-Pilot** (€3.500–€6.000 einmalig für 60–90 Tage, voll anrechenbar auf Jahr 1, inkl. Jetson-/IPC-Tuning, ROS-2-Anbindung und DSFA-Zuarbeit). Im Produktivbetrieb greifen **Commercial OEM Starter** (€6.000–€9.600/Jahr bzw. €500–€800/Monat für bis zu 25 Roboter oder 1 lokales B2B-ISV-Produkt inkl. CRA-SBOM und Security-Patches), **Commercial OEM Growth** (€18.000–€24.000/Jahr für 26–150 Roboter) sowie **Enterprise / Unlimited Fleet** (€36.000–€48.000/Jahr gedeckelt bzw. optionale OEM-Royalty von €25–€45/Roboter/Jahr ab 250 Einheiten mit Jahres-Cap und Source-Code-Escrow).

  

### 2. Vertrauensbildung bei Bus-Faktor 1

B2B-Einkäufer und Robotik-CTOs akzeptieren einen Solo-Entwickler als Infrastruktur-Lieferanten, wenn das Ausfallrisiko durch vier harte Mechanismen vertraglich und technisch neutralisiert wird:

  

1. **AGPLv3-Transparenz + „Continuity-Fallback“-Klausel:** Im Gegensatz zu Closed-Source-Komponenten (wie SQLite SEE) kann jedes Engineering-Team Contextras Rust-Quellcode sofort vollständig auditieren. Eine vertragliche Kontinuitätsklausel in der kommerziellen OEM-Lizenz gewährt dem Kunden bei Geschäftsaufgabe oder anhaltender Verletzung von CRA-Security-Patch-SLAs automatisch ein unbefristetes, nicht-exklusives Nutzungs- und Änderungsrecht am lizenzierten Stand ohne AGPLv3-Offenlegungspflicht.
    
2. **EU-Source-Code-Escrow mit Build-Verifikation:** Reale Marktpreise 2026 belegen die Wirtschaftlichkeit selbst bei kleinem Kundenstamm (`[Belegt]`): **EscrowTech** startet bei **$1.595/Jahr** (+ $995 Setup; Multi-Beneficiary-Master-Escrow ab **$1.390/Jahr**), **Escrow London** (EU-Vault, €2,5 Mio. Berufshaftpflicht inklusive) bei **€2.145/Jahr** + Setup, **Codekeeper** bei **$189/Monat** ($2.268/Jahr + $499 Setup; Pro inkl. automatisierter Build-Verifikation **$419/Monat**). Bei konservativen 5 Jahreskunden (€40.800 ARR) beansprucht ein EU-Master-Escrow nur ~5,3 % des ARR, bei 8 Kunden (€114.000 ARR) unter 2 %. Das Escrow wird ab dem ersten Jahresvertrag aktiviert, aber bereits im Pilotangebot zugesichert.
    
3. **Eingefrorene C-ABI (****`contextra-ffi`****) & verlustfreie Exit-Fähigkeit:** Opake Handles, `struct_size`-Versionierung, `ctx_abi_version`, ASan/LSan-geprüfte C-Beispiele (`D-190`), stabiles Speicherformat (`STORE_FORMAT = 8`) und ein CLI-Exportpfad garantieren, dass Kunden keinen Lock-in eingehen.
    
4. **Reproduzierbare Härtungs- und CRA-Artefakte:** Öffentlich ausführbare Nachweise schlagen jedes Marketing-Deck: die Byte-Offset-Power-Loss-Matrix (`D-183`), ein `ENOSPC`-Loopback-Test auf echtem `ext4`, das Zero-Panic-Clippy-Gate, ein fehlerfreies `cargo deny check` mit leerer Ausnahmeliste, automatisch generierte CycloneDX-SBOMs je Release sowie reproduzierbare Jetson-Orin-NX-Benchmarks.
    

### 3. Kapitaleffiziente Go-to-Market-Hebel für die ersten 3 bis 5 Pilotkunden

Um mit minimalem Budget rasch bezahlte Referenzen zu gewinnen, empfiehlt sich eine **zweigleisige Sequenz**: schnelle Validierung von **Release 1.0** über deutsche B2B-MCP-Partner (§ 203 StGB) parallel zum Aufbau der **Release-1.1-Robotik-Pipeline**.

  

#### Hebel 1: Separates ROS-2-Referenz-Repository & „Jetson-Orin-Foltertest“

Ein MIT/Apache-2.0-lizenziertes Adapter-Repo (`contextra-ros2-memory`) bindet `contextra-ffi` an ROS 2 Jazzy + `rmw_zenoh` + lokales VLM/Ollama an. Den technischen Durchbruch erzeugt ein reproduzierbarer Benchmark-Artikel auf einem **NVIDIA Jetson Orin NX 16 GB**, der vier reale Feldausfälle testet: (1) harter Stromausfall unter Schreiblast, (2) 100 % volle Platte (`ENOSPC` — Qdrant-Core `SIGBUS` vs. Contextra `ReadOnlyDegraded` + `erase`), (3) Offline-Neustart ohne RTC-Batterie/NTP und (4) `verify-erased` Byte-Scan. Die Distribution erfolgt kostenlos über **ROS Discourse**, **Hacker News (****`Show HN`****)**, **`r/ROS`**, **`r/rust`** sowie die Discords von **Eclipse Zenoh**, **`dora-rs`** und **`copper-rs`**.

  

#### Hebel 2: MCP-Registry-Distribution & DSFA-Lead-Magnet (Release 1.0)

Für `contextra-mcp` ist der erste Pflichtschritt das Publishing in der **Official MCP Registry** (`registry.modelcontextprotocol.io` via `mcp-publisher` unter verifizierter Reverse-DNS-Domain `de.contextra/mcp`), da diese automatisch Downstream-Indizes (`MCPfinder`, `findmcp.dev`, perspektivisch `PulseMCP`) speist. Unmittelbar darauf folgen das Claiming auf **Glama** (`glama.ai`, 145.109 Server Stand 15.12.2026, via `glama.json` für das Qualitäts-/Security-Scoring) sowie Einreichungen bei **`awesome-mcp-servers`** (~97k Stars), **`mcp.so`** und **`cursor.directory`** (Smithery stellte Proxy und API am 31.10.2026 ein und fungiert nur noch als Verzeichnis unter Arcade). Flankiert wird der Launch durch einen frei herunterladbaren, technisch ausgefüllten **DSFA- & DIN-EN-ISO/IEC-27555-Musterbaustein** (analog zum Basebox-Ansatz) gezielt für deutsche Kanzlei-, Steuerberater- und Praxis-IT-Systemhäuser unter direktem Bezug auf § 203 StGB und das Mittwald-MCP-Postmortem.

  

#### Hebel 3: Gezielte Cluster- und Messe-Ansprache Q1/Q2 2027 (ohne Messestand-Budget)

Im **Münchner TUM/MIRMI-Ökosystem** betreut `robo.innovate` über 78 Robotik-Teams im Munich Urban Colab und in Garching (u. a. Navel Robotics, Devanthro, Filics, Sewts). Da UnternehmerTUM-Programme mindestens zwei Gründer verlangen, ist der optimale Hebel für einen Solo-Gründer das Angebot eines kostenlosen technischen Gast-Workshops (_„Power-Loss-Safe & GDPR-Verifiable On-Device Memory on Jetson“_) sowie die persönliche Teilnahme an der **3rd German Robotics Conference (17. März 2027, TUM)** und der **automatica 2027 (22.–25. Juni 2027, Messe München, inkl.** **_Physical AI Arena_** **&** **_HealthTech Insights_****)**.

  

Im Raum **Stuttgart/Tübingen (Cyber Valley)** vernetzt das Start-up Network über 100 KI-/Robotik-Teams (u. a. Sereact, NODE Robotics, TakTile Robotics); die **LogiMAT 2027 in Stuttgart (16.–18. März 2027)** ermöglicht kostengünstige Vor-Ort-Gespräche direkt an den Ständen von NODE Robotics, MetraLabs, Nomagic und AMR-Herstellern. Im **ETH-Zürich-Cluster** (Theseus Robotics mit Q1-2027-DACH-Piloten, Ascento, ANYbotics, Flexion Robotics) sowie im **dänischen Odense/DTU-Ökosystem** (**Odense Robotics** mit 100+ Firmen, ~60 % unter 10 Mitarbeitende, plus **DTU Skylab**; Flagship-Event _Week of Robotics / ROBOTBRAG_, 2026 im Mai ausgetragen) bieten sich direkte CTO-Vorstellungen an. Für Nordamerika liefert das **MassRobotics Healthcare Robotics Startup Catalyst** in Boston (Cohort 6 läuft Feb.–Juni 2027 mit Fokus auf _„Edge AI and On-Device Compute for Healthcare Robotics“_ und _„Cybersecurity & SBOMs“_; Showcase auf der **Robotics Summit & Expo, 2.–3. Juni 2027**) den präzisesten Kanal zu Klinikrobotik-Teams, ergänzt durch das **European Robotics Forum (ERF) 2027 in Birmingham (2.–4. März 2027)**.

  

---

## 90-Tage-Aktionsplan: Übergang von Release 1.0 zu den ersten 3 bis 5 bezahlten Pilotprojekten

Der Plan startet unmittelbar ab dem Stichtag (**16. Dezember 2026 → 15. März 2027**) und koppelt die technischen Gates aus `SPEC.md` §8.8 an die regulatorischen und Messe-Termine im Q1 2027.

### Phase 1 (Tage 1–30: 16. Dez. 2026 – 15. Jan. 2027) — Gate A schließen, Release 1.0 shippen & MCP-Distribution starten

1. **Gate-A-Blocker im Code schließen (Pflicht vor Kundenkontakt):** P0-Bug `B-706` (nebenläufiges `upsert`/`erase`) beheben, SSTable-Lesepfad auf `pread` + SIEVE-Block-Cache als Default umstellen (`B-501`), Suche vom Tokio-Executor entkoppeln (`B-704`), `ahash`-Determinismus-Lint aktivieren (`B-44`), Stromausfall-Vollmatrix in CI integrieren (`B-42`) und reale `r1-measure`-Baseline auf Linux `x86_64` protokollieren (`B-43`).
    
2. **Lizenz- und CRA-Verpackung abschließen:** `Cargo.toml` vor dem 1.0-Tag auf Dual-Licensing (**AGPLv3 + kommerzielle OEM-Lizenz**) umstellen, einen 2-seitigen **Startup- & Pilot-Evaluierungsvertrag (€0, 90–180 Tage, max. 5 Geräte / 1 Server)** juristisch prüfen lassen und automatische **CycloneDX-/SPDX-SBOMs** in die Release-Pipeline einbauen.
    
3. **R2-Zielhardware in Betrieb nehmen:** Ein **NVIDIA Jetson Orin NX 16 GB** beschaffen (`~$599` Modulpreis laut Hardware-Guide, geschätzt `€750–€950` als Carrier-Kit inkl. NVMe), Linux-`aarch64`-CI/Tests automatisieren und den Aufwand für ARM64-NEON-SQ8-Kernels (`u8`) in `contextra-simd` evaluieren.
    
4. **Release 1.0 & MCP-Launch durchführen:** `contextra` v1.0.0 veröffentlichen; `contextra-mcp` sofort in der **Official MCP Registry** (`de.contextra/mcp`), auf **Glama** (mit `glama.json`), in `awesome-mcp-servers` und `mcp.so` registrieren. Fertiges **DSFA- & DIN-EN-ISO/IEC-27555-Datenblatt** (inkl. Garantiegrenze `D-101` und `verify-erased`-Musterreport) auf der Projekt-Website live schalten.
    

### Phase 2 (Tage 31–60: 16. Jan. – 14. Feb. 2027) — Release-1.1-Pilotprofil, Jetson-Beweis & gezieltes Outreach

1. **Regulatorischen Meilenstein am 20. Januar 2027 bespielen:** Zum Inkrafttreten der **EU-Maschinenverordnung (EU) 2023/1230** technischen Deep-Dive veröffentlichen (_„Warum Embedded-Datenbanken auf Jetson bei ENOSPC, Power-Loss und Art. 17 DSGVO brechen — und wie wir es getestet haben“_).
    
2. **Release-1.1-Pilotprofil (Gate B) ausliefern:** `search_within` (L1 ≤ 20 ms / L2 ≤ 500 ms Permits), `try_observe` (P0–P3, 8 MiB Reserve), `CLOCK_BOOTTIME` + `boot_id`, `erase_source` und die eingefrorene C-ABI **`contextra-ffi`** (mit ASan/LSan-geprüftem C-Beispiel) fertigstellen.
    
3. **Separates ROS-2-Benchmark-Repo veröffentlichen (****`contextra-ros2-memory`****):** MIT/Apache-2.0-Adapter über `contextra-ffi` für ROS 2 Jazzy + `rmw_zenoh` plus reproduzierbares **Jetson-Orin-NX-Test-Skript** (Power-Cut, `ENOSPC`-Loopback-Test, Uhrsprung ohne NTP, `verify-erased`). Distribution über **ROS Discourse**, **Hacker News (****`Show HN`****)**, **`r/ROS`** und die **Zenoh-/dora-rs-Discords**.
    
4. **Robotik-Outreach (Track A — 30 CTOs/VPs Engineering):** Personalisierte Ansprache (mit 90-Sekunden-Jetson-Crash-Video + 90-Tage-Evaluierungslizenz) an priorisierte DACH-/EU-Targets (Navel Robotics, Devanthro, Filics, NODE Robotics, Theseus Robotics vor deren Q1-2027-Supermarkt-Piloten, Ascento, Energy Robotics, MetraLabs, Sewts, Flexion Robotics, Coalescent Mobile Robotics, Akara Robotics, Enchanted Tools) sowie Rust-Adopter (Pollen/HF, Tau Robotics, Bonsai Robotics).
    
5. **B2B-ISV-Outreach (Track B — 20 Entscheider):** Gezielte Ansprache deutscher LegalTech-, Steuerberater- und Praxis-KI-Systemhäuser (§ 203 StGB) mit `contextra-mcp` v1.0 und dem fertigen DSFA-/ISO-27555-Baustein als einbettbare OEM-Komponente.
    

### Phase 3 (Tage 61–90: 15. Feb. – 15. März 2027) — Bus-Faktor-Absicherung, Vor-Ort-Demos & Pilot-Abschlüsse

1. **Vertrags- und Escrow-Paket abschlussfertig machen:** Standard-Pilotvertrag (60–90 Tage, `€3.500–€6.000` voll anrechenbar auf `€9.600`-Starter-OEM-Jahreslizenz) samt konkretem EU-Escrow-Angebot (z. B. **Escrow London** €2.145/Jahr oder **EscrowTech** $1.595/Jahr) als vorbereitete Anlage gegen Bus-Faktor-1-Einwände bereithalten.
    
2. **Cluster-Multiplikatoren aktivieren:** Über `robo.innovate` (TUM MIRMI München), das Cyber Valley Start-up Network (Stuttgart/Tübingen) und Odense Robotics einen kostenlosen 45-Minuten-Tech-Talk (_„On-Device Robot Memory under Power-Loss, ENOSPC & GDPR“_) ansetzen.
    
3. **Persönlicher Vor-Ort-Sprint Mitte März 2027:** Besuch der **LogiMAT 2027 in Stuttgart (16.–18. März 2027)** und der **3rd German Robotics Conference in München (17. März 2027)** mit laufendem Jetson-Orin-NX-Demo-Koffer für vorab terminierte 15-Minuten-Live-Demos direkt bei Ausstellern (NODE Robotics, MetraLabs, Nomagic) sowie Vor-Ort-Termine in München und Zürich.
    
4. **Messbares 90-Tage-Ziel (****`[Zielvorgabe]`****):** Mindestens **10–15 aktive kostenlose Evaluierungen** (ROS-2-Adapter + `contextra-mcp`), konvertiert in **3 bis 5 bezahlte Integrations-Piloten** (Zielmix: 2–3 Robotik-OEMs + 1–2 DACH-B2B-KI-ISVs; **€10.500–€30.000 Cash-Validierung**) als Referenz-Pipeline vor der **automatica 2027 (22.–25. Juni 2027, München)** und als Basis für das Jahr-1-Ziel von €40.800–€114.000 ARR.