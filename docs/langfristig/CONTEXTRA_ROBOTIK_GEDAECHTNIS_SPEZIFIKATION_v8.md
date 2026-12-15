# CONTEXTRA — Autarkes Langzeitgedächtnis für Robotik
## Master-Spezifikation v8.0

*Stand: 2026-12-15 · Status: Entwurf zur Freigabe · Sprache: Deutsch · Eigenständiges Dokument*

Dieses Dokument ist in sich vollständig. Es setzt keine andere Spezifikation, kein Entscheidungsregister und keinen früheren Bericht voraus. Alle Parameter, Formeln, Schwellenwerte, Invarianten und Abnahmekriterien, die für Bau und Abnahme nötig sind, stehen hier. Es ersetzt alle bisherigen Spezifikations- und Planungsdokumente des Projekts.

---

## 0. Dokumentstatus, Lesehinweise und Ehrlichkeitsregeln

### 0.1 Zweck

Contextra ist ein **eingebettetes, crash-sicheres, selbstregulierendes Langzeitgedächtnis** für autonome Roboter. Es läuft ohne Cloud, auf begrenzter Hardware (Akku, kleiner RAM, Flash/SSD), über Monate und Jahre, in einer sich verändernden Umgebung. Es speichert, findet, verdichtet, vergisst und löscht Erinnerungen des Roboters nachweisbar und mit festem Ressourcenbudget.

### 0.2 Verbindlichkeitsstufen

| Wort | Bedeutung |
|---|---|
| **MUSS / DARF NICHT** | Zwingende Anforderung. Verstoß = Abnahme nicht bestanden. |
| **SOLL / SOLL NICHT** | Regelfall. Abweichung nur mit schriftlicher Begründung. |
| **KANN** | Optional. |

### 0.3 Evidenzklassen (jede Funktion trägt genau eine)

| Kürzel | Bedeutung |
|---|---|
| **[V]** | Verifiziert: im Code vorhanden und durch einen Test- oder Werkzeuglauf belegt (Basis: Projektstand Spec v7.0, Dezember 2026). |
| **[S]** | Statisch geprüft: im Quelltext gelesen, nicht laufzeitgetestet. |
| **[W]** | Wiederherstellung: Der Code existierte in der Projekthistorie (Sept.–Dez. 2026), wurde entfernt oder reduziert und ist hier als Zielzustand neu spezifiziert. Aus der Git-Historie rückholbar. |
| **[Z]** | Soll/Ziel: verbindlicher Zielzustand, noch nicht umgesetzt. |
| **[E]** | Entwurf: in diesem Dokument neu, robotikspezifisch, noch nirgends umgesetzt oder gemessen. |
| **[P]** | Parameter-Startwert: begründet gewählt, aber ungemessen. Muss vor Produktivfreigabe kalibriert werden. |

### 0.4 Reifegradleiter (Freigabe-Gate je Funktion)

Jede Funktion durchläuft diese Stufen. Keine Stufe darf übersprungen werden.

| Stufe | Name | Bedingung |
|---|---|---|
| **G0** | Skelett | Typen und Signaturen vorhanden, kein Verhalten. |
| **G1** | Implementiert | Verhalten vorhanden, hinter Feature-Flag, Default **aus**. |
| **G2** | Geprüft | Unit-, Property- und Fehlerinjektionstests grün; Invarianten getestet. |
| **G3** | Gemessen | Benchmark auf dem Referenzgerät mit gepaarter Messung gegen die einfachere Alternative; Gewinn ≥ Schwelle (Kap. 15). |
| **G4** | Feldvalidiert | Läuft ≥ 14 Tage (Roboter oder Replay realer Logs) ohne Regression; Schatten-Betrieb ohne Abweichung über Gate. |
| **G5** | Standard | Default **an** für das jeweilige Profil. |

**Grundregel:** Eine Funktion wird erst Default, wenn sie gegen die einfachere Alternative **gemessen** gewonnen hat. „Klingt klug“ ist kein Nachweis.

### 0.5 Ehrlichkeitsregeln für alle Produkttexte

1. Leistungs- und Genauigkeitszahlen aus der Literatur sind **keine** Contextra-Messwerte und dürfen nicht als solche kommuniziert werden.
2. Eine Funktion unter G3 darf nicht als „produktionsreif“ beworben werden.
3. Die Löschgarantie gilt nur im in Kap. 11.4 definierten Umfang.
4. Robotik-Entwürfe [E] sind Vorschläge, bis ein Pilotpartner sie am realen System bestätigt.

---

## 1. Vision, Zielgruppe, Abgrenzung

### 1.1 Problem

Ein langlebiger, autonomer Roboter (Service, Pflege, Logistik, Inspektion, Landwirtschaft) arbeitet ohne ständige Cloud-Anbindung, mit begrenztem Akku und RAM, und muss über Monate zuverlässig bleiben, obwohl sich die Welt ändert. Daraus folgen acht Probleme, die ein Gedächtnissystem lösen muss:

| # | Problem | Folge ohne Lösung |
|---|---|---|
| P-1 | Speicher wächst unbegrenzt | Flash/RAM voll, Suche wird langsam, Betrieb bricht ab |
| P-2 | Stromausfall mitten im Schreiben | Korrupte Datenbank, Roboter „vergisst“ alles oder startet nicht |
| P-3 | Suche über viele Erinnerungen mit wenig RAM | Entweder zu langsam oder zu speicherhungrig |
| P-4 | Gefilterte Suche („nur Küche, letzte Woche“) | Normale Vektorsuche verliert Treffer bei strengen Filtern |
| P-5 | Zusammenhänge statt Einzelfakten | Roboter findet Fakten, versteht aber keine Ursache-Wirkung-Ketten |
| P-6 | Umwelt ändert sich (Möbel, Personen, Verschleiß) | Veraltetes Wissen führt zu Fehlverhalten (Drift) |
| P-7 | Latenzbudget des Regelkreises | Gedächtnisabfrage darf Reaktionen nie blockieren |
| P-8 | Datenschutz und Nachvollziehbarkeit | Haushalts-/Pflegeroboter speichern Personendaten; „Warum hat er das getan?“ muss beantwortbar, „vergiss das“ nachweisbar sein |

### 1.2 Produktversprechen

1. **Crash-sicher:** Jeder Schreibvorgang ist atomar; nach Stromverlust startet das System in einem konsistenten Zustand.
2. **Budgetgebunden:** RAM, CPU-Zeit, Flash-Verschleiß und Energie je Operation sind begrenzt und messbar.
3. **Selbstregulierend:** Das System passt Suchaufwand, Modellwahl, Vergessen und Verdichtung selbst an — mit Sicherheitsgrenzen und Schattenbetrieb.
4. **Erklärbar:** Jedes Suchergebnis trägt Herkunft (Signal, Rang, Score, Quelle, Zeit).
5. **Löschbar mit Nachweis:** Physisches Löschen aus den aktiven Dateien samt prüfbarem Nachweis.
6. **Offline:** Kein offener Netzwerk-Port im Kern, keine Cloud-Pflicht.

### 1.3 Zielgruppe

| Gruppe | Bedarf |
|---|---|
| Robotik-Startups (Service-, Pflege-, Logistik-, Inspektionsroboter) | Fertiges Gedächtnis statt Eigenbau; Nachweisbarkeit gegenüber Kunden und Prüfern |
| Systemintegratoren | Stabile Schnittstelle (Rust, C-ABI, Python, ROS 2), klare Ressourcenprofile |
| Embedded-KI-Teams | Lokale Sprachmodelle mit Gedächtnis, ohne Cloud |

### 1.4 Nicht-Ziele (Version 1.0)

- **Kein Echtzeit-Regelkreis:** Contextra steuert keine Aktoren und liegt nie im Pfad einer Sicherheitsfunktion (Kap. 2.4, INV-ROB-1).
- Keine Echtzeit-Audio-/Spracherkennung, keine Bildverarbeitung (Contextra speichert Ergebnisse davon, berechnet sie nicht).
- Keine eigene Modellinferenz im Kern (externe Backends sind austauschbar).
- Kein horizontales Sharding, kein P2P-Sync, kein Flottenabgleich in 1.0 (Kap. 12.5, vorbereitet, zurückgestellt).
- Keine GUI, keine eigene Benutzerverwaltung.
- Keine Rechtsberatung; Compliance-Exporte sind Hilfsmittel.

### 1.5 Produktformen

| Form | Beschreibung | Status |
|---|---|---|
| Rust-Bibliothek `contextra` | Fassade: `open`, `ingest`, `search`, `recall`, `delete`, `erase`, `verify_erased`, `close` | [V] Basis |
| C-ABI (`contextra-ffi`) | Stabile C-Schnittstelle für C/C++-Robotiksoftware | [Z] |
| Python-Bindings (`contextra-py`) | PyO3, für Prototypen und Auswertung | [Z] |
| ROS-2-Brücke (`contextra-ros2`) | Eigener Knoten, Topics für Ereignisse und Dienste für Abfragen | [E] |
| CLI `contextra` | `ingest`, `search`, `delete`, `verify-erased`, `doctor`, `wal inspect`, `eval` | [V] Teilmenge / [Z] Rest |
| MCP-Server (stdio) | Werkzeugschnittstelle für Agenten, standardmäßig nur lesend | [V] |

### 1.6 Leitprinzipien

1. **Gedächtnis ist nie im Regelkreis.** Reflexe und Sicherheitsfunktionen funktionieren ohne Contextra.
2. **Messen vor Aktivieren.** Jede adaptive Funktion startet im Schattenbetrieb.
3. **Budget zuerst.** Jede Operation hat Zeit-, Speicher- und Energiegrenzen.
4. **Fail-closed.** Im Zweifel ablehnen, melden, degradieren — nie still falsche Ergebnisse liefern.
5. **Determinismus.** Gleiche Eingaben, gleicher Zustand, gleicher Seed → gleiches Ergebnis (nur Schlüsselmaterial ist ausgenommen).
6. **Herkunft vor Vertrauen.** Jede Erinnerung trägt Quelle, Zeit und Vertrauensstufe.
7. **Einfacher Kern, zuschaltbare Intelligenz.** Speicher + Suche + Löschung funktionieren vollständig ohne jeden adaptiven Algorithmus.

---

## 2. Systemarchitektur

### 2.1 Drei Ebenen

```
┌──────────────────────────────────────────────────────────────┐
│ STEUEREBENE (nicht Teil von Contextra)                       │
│ Sensorik · Regelkreise · Sicherheitsfunktionen · Aktorik     │
└──────────────┬───────────────────────────────▲───────────────┘
               │ Ereignisse/Beobachtungen       │ Erinnerungen (nur Daten,
               │ (asynchron, nie blockierend)   │ nie Befehle)
┌──────────────▼───────────────────────────────┴───────────────┐
│ GEDÄCHTNISEBENE (Hot Path, harte Deadlines)                  │
│ Schreiben (Commit) · Hybridsuche · Packer/Recall             │
└──────────────┬───────────────────────────────▲───────────────┘
               │ Wartungsaufträge               │ Ergebnisse
┌──────────────▼───────────────────────────────┴───────────────┐
│ REFLEXIONSEBENE (Hintergrund, niedrige Priorität)            │
│ Konsolidierung · Decay · Drift-Wächter · Kalibrierung ·      │
│ Compaction · Graph-Pflege · Selbstmessung                    │
└──────────────────────────────────────────────────────────────┘
```

### 2.2 Ring-Modell (Abhängigkeitsrichtung)

Abhängigkeiten zeigen nur in denselben oder einen niedrigeren Ring. Ring 0 enthält kein `tokio` in normalen Abhängigkeiten. `unsafe` ist nur in zwei Inseln erlaubt.

| Ring | Crates | Verantwortung |
|---|---|---|
| **0** | `contextra-types` | Domänentypen, Fehlertyp (≤ 24 Byte), Filter-AST, Kernkonstanten |
| | `contextra-ports` | Trait-Schnittstellen (`Clock`, `Rng`, `Vfs`, `Embedder`, `CommitApplier` …) |
| | `contextra-sys` | **Unsafe-Insel 1:** `fsync`, `sync_dir`, `write_atomic`, `DirLock`, `mlock`, `pread` |
| | `contextra-simd` | **Unsafe-Insel 2:** Distanzkerne (AVX2/AVX-512/NEON/Scalar, Laufzeit-Dispatch) |
| | `contextra-crypto` | AEAD (AES-256-GCM-SIV), HKDF, Argon2id, Ed25519, HMAC-Ketten |
| | `contextra-vector` | HNSW, SQ8, RaBitQ, DiskANN, ACORN, adaptives `ef` |
| | `contextra-text` | BM25/BM25F, Block-Max-WAND, Analyzer |
| | `contextra-graph` | CSR-Wissensgraph, Hyperkanten, PPR, TL-HFD, APPRH, PathRAG, Leiden, Perkolation |
| | `contextra-rank` | Fusion (RRF, ScoreNormalized, DiBuD), Kalibrierung, Erklärbarkeit |
| | `contextra-adapt` | PID, Bandits (LinUCB, FC-TS, RIE), Drift (Lyapunov, Catoni), Off-Policy-Auswertung |
| **1** | `contextra-store` | LSM, `MFW5`-WAL, `CSG2`-Segmente, MVCC/SSI, Compaction, Löschkern |
| | `contextra-kvcache` | Prefix-Radix-KV-Cache, KIVI-Quantisierung, Eviction |
| | `contextra-checkpoint` | Zeitreise-Register, Pins |
| **2** | `contextra-ingest` | Chunker, Format-Leser, Beobachtungs-Adapter |
| | `contextra-infer-http` | HTTP-Embeddings/Generierung (lokal, z. B. Ollama, OpenAI-kompatibel) |
| | `contextra-infer-candle` | Optionale lokale GGUF-Inferenz, Grounding-Validator |
| | `contextra-privacy` | Egress-Gateway, PII-Tresor, Sanitisierung |
| | `contextra-sandbox` | WASI-Sandbox (Wasmtime) |
| **3** | `contextra-engine` | Collections, Dokumentmodell, `submit_commit`, Hybridsuche, Packer, Löschkette |
| | `contextra-cognition` | Konsolidierung, Decay-Pflege, Widerspruchsregister |
| | `contextra-router` | Modell-/Profilwahl über Bandits und Drift |
| | `contextra-agent` | Missions-Schleife, Dead-Letter-Queue, Budget |
| **4** | `contextra` | Öffentliche Fassade, Composition Root |
| | `contextra-mcp`, `contextra-cli`, `contextra-ffi`, `contextra-py`, `contextra-ros2` | Schnittstellen |

Die Ring-Regeln sind in einer maschinenlesbaren Datei (`capabilities.toml`) festgehalten und werden durch Architektur-Tests erzwungen. [V]

### 2.3 Datenflüsse

**Schreibweg (Hot Path)**

```
Beobachtung → Normalisierung/Chunking → (optional) Embedding
  → CommitRequest{ops, ChunkSlots, Vis} → Group-Commit
  → MFW5-WAL (CRC, optional HMAC) → fsync → MemTable
  → (Flush) → SSTable/CSG2-Segment → Manifest
  → Index-Anwendung (Vektor, Text, Graph) über CommitApplier
```

**Lesepfad (Hot Path)**

```
Anfrage{text?, vektor?, anker?, filter, k, deadline, scope}
  → Pin-first: ein CommitSeq für alle Signale
  → Signale parallel: Vektor (ACORN bei Filter) · Text (BM25/WAND) · Graph (PPR/…)
  → Fusion (RRF/DiBuD) → Kalibrierung → Filter (bitemporal, Scope, Vertrauen)
  → (optional) Rerank → Packer (Kontextblock mit Herkunft)
  → Antwort{treffer, provenienz, degraded_signals, confidence}
```

**Reflexionsweg (Hintergrund)**

```
Scheduler (Energie-/Last-bewusst) → Decay-Pass → Konsolidierung (Sleep-Cycle)
  → Graph-Pflege (Leiden, Edge-Reinforcement, Perkolation)
  → Drift-Prüfung → Kalibrierung → Compaction → Selbstmessung/Metriken
```

### 2.4 Die Echtzeitgrenze (zentrale Robotik-Regel) [E]

Contextra definiert vier Latenzklassen. Jede Lese-API nimmt eine `Deadline` entgegen und gibt bei Ablauf das **bis dahin beste Ergebnis** zurück, mit `degraded_signals` und `deadline_hit = true` (Anytime-Verhalten).

| Klasse | Zweck | Budget (Zielwert [P]) | Verwendet Contextra? |
|---|---|---|---|
| **L0 Reflex** | Sicherheitsstopp, Regelkreis, Kollisionsvermeidung | ≤ 1 ms | **Nein.** Niemals. |
| **L1 Schnellabruf** | „Wo liegt X?“, aktuelle Aufgabe fortsetzen | ≤ 20 ms (BM25/Graph-Cache) | Ja, nur schlanke Pfade |
| **L2 Deliberation** | Planung, Dialog, Ursachenanalyse | ≤ 100–500 ms | Ja, volle Hybridsuche |
| **L3 Reflexion** | Verdichten, Vergessen, Kalibrieren | Minuten, unterbrechbar | Hintergrund |

**Regeln:**
- Ein Schreibaufruf aus der Steuerebene ist **asynchron** (Warteschlange mit fester Obergrenze). Ist sie voll, wird die Beobachtung nach Prioritätsregel (Kap. 4.6) verworfen und gezählt — nie blockiert.
- Die Gedächtnisebene darf bei Überlast (`PressureLevel::Critical`) Reflexion pausieren, Suche degradieren (BM25-only), Schreiben ablehnen — aber nie die Steuerebene verzögern.

### 2.5 Roboterklassen und Deployment-Profile

| Profil | Zielhardware [E] | Durability | Löschmodus | MemTable | max. RAM | Group-Commit | Cache-Shards | Aktive Algorithmen (Default) |
|---|---|---|---|---|---|---|---|---|
| **Micro** | Cortex-A, 512 MB–1 GB RAM, eMMC/SD | MemoryOnly + periodischer Snapshot, oder `WalNoHmac` | Tombstone | 8 MiB | 64–128 MiB | 200 µs | 2 | BM25, Flat/SQ8, PID-Pool |
| **Edge** (Standard) | Jetson-/NUC-Klasse, 4–16 GB | `WalNoHmac` | Tombstone | 64 MiB | 512 MiB | 2.000 µs | 8 | + HNSW, ACORN, RRF, Decay, Perkolation |
| **Base** | x86/ARM-Server auf der Basisstation, ≥ 16 GB | `WalNoHmac` | CryptoShred | 256 MiB | 4 GiB | 10.000 µs | 32 | + Bandits, Konsolidierung, Graph-Diffusion |
| **Regulated** | Pflege/Medizin/öffentlicher Raum | `Full` (WAL + HMAC) | CryptoShred | 256 MiB | 4 GiB | 10.000 µs | 32 | alles, plus Löschnachweis, Auditkette |

**Auflösungsregeln des Profils (`PerformanceProfile::resolve`)**: Compliance → `Full`, synchrone Reparatur, aktiver Löschnachweis, Ring `Sovereign`. Balanced → `WalNoHmac`, Hintergrundreparatur, kein Nachweis. BareMetal → `MemoryOnly`, Hintergrundreparatur, kein Nachweis. Fehler: aktiver Nachweis + `TombstoneOnly` → `KvDeleteMismatch`. `MemoryOnly` + Löschnachweis → verboten (INV-DURABILITY-RING). [V]

---

## 3. Engineering-Regeln und Invarianten

### 3.1 Engineering-Regeln (R-1 … R-12)

**R-1 Zero-Panic und kein stilles Verwerfen.** Im Produktionscode sind `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, ungeprüftes Indexieren und `await` unter einem synchronen Lock verboten (Lints als Fehler). Fehler dürfen nicht still verworfen werden (`Result::ok`, `unwrap_or_default` über eine Lint-Konfiguration eingeschränkt). Verbindliches Gate: `cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable`. [V]

**R-2 Unsafe-Inseln und Geheimnisse.** `#![forbid(unsafe_code)]` überall außer `contextra-sys` und `contextra-simd`. Jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar. Schlüsseltypen implementieren weder `Clone`, `Default` noch `Serialize`; `Debug` ist geschwärzt; Zeroize beim Verwerfen. [V]

**R-3 Determinismus.** Zeit nur über den `Clock`-Port, Zufall nur über den `Rng`-Port (Ausnahme: Schlüssel-/Salt-Erzeugung). Keine `std::collections::HashMap/HashSet` in deterministischer Kernlogik (`BTreeMap` oder `ahash`/`twox-hash` mit festem Seed). Alle Algorithmen mit Zufall (HNSW-Schichten, Leiden, Bandits, Thompson-Ziehung, Sketching) beziehen Seeds aus dem `Rng`-Port. [V] Basis / [Z] für HNSW-Schichtzuweisung und Bandits.

**R-4 Durable Write.** Einziger Pfad für dauerhafte Schreibvorgänge ist `contextra-sys`: `fsync`, `sync_dir` (liefert `DirSyncStatus`), `write_atomic`, `DirLock`. Nach einem echten `sync_*`-Fehler ist der Handle `Poisoned`; es gibt keinen zweiten `fsync`-Versuch (ein fehlgeschlagener `fsync` hinterlässt auf vielen Systemen einen unbestimmten Seitenzustand). [V]

**R-5 Lock-Ordnung.** Ring 0 ohne `tokio`, kein `.await` unter synchronem Lock. Rangordnung im Store (unter `debug_assertions` geprüft): `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`. [V]

**R-6 Fehlerdesign.** `size_of::<ContextraError>() ≤ 24`; neue Varianten nur am Ende; jeder Fehler hat eine `ErrorClass`. Kein pauschales Abbilden unterschiedlicher Ursachen auf `Internal`. [V]

**R-7 Lieferkette.** `cargo deny check` als Gate: 0 offene Sicherheitsmeldungen, 0 Lizenz- und Ban-Verstöße. Keine Abhängigkeit mit bekannter Sicherheitslücke im Produktionspfad. [Z]

**R-8 Prüfsummen.** CRC-32 (IEEE) für Frames, Blöcke, Header; BLAKE3 für Inhalts-Hashes und Integrität; XXH3 für nicht-kryptografische Hot-Path-Hashes. [V]

**R-9 Build-Profile.** `overflow-checks = true` in Release und Bench. [V]

**R-10 I/O-Fehlerpfade.**
- `fsync`-Fehler im WAL → Batch `DurabilityOutcomeUnknown`, Store `Poisoned`, kein Retry. [V]
- ENOSPC bei Flush/Compaction → `ReadOnlyDegraded` (Lesen, Löschen/`erase` bleiben möglich). [V]
- ENOSPC beim WAL-Anhang: Mit `erase_reserve_bytes > 0` füllt der Writer das WAL vor jeder Zustandsänderung vor; bei ENOSPC wird die `RESERVE`-Datei freigegeben, der Write mit `Rejected(ReadOnlyDegraded)` abgelehnt, Löschungen laufen weiter, die Rückkehr legt `RESERVE` neu an. Ohne Reserve → `Poisoned`. **Für Roboter MUSS `erase_reserve_bytes > 0` Standard sein**, weil ein voller Datenträger im Feld der Normalfall nach Monaten ist. [V]

**R-11 Abnahme gegen das Produkt.** End-to-End-Tests laufen gegen das Release-Binary ohne Testfeatures. [Z]

**R-12 Rot-Probe.** Jedes neue Gate wird einmal absichtlich rot geprüft, bevor es als Gate gilt. [V]

### 3.2 Invarianten-Register

| Kürzel | Invariante |
|---|---|
| P-1 | `#![forbid(unsafe_code)]` außerhalb der zwei Unsafe-Inseln |
| P-2 | `unwrap`/`expect`/`panic` im Produktionscode verboten |
| P-5 | Abhängigkeiten nur in denselben oder einen tieferen Ring |
| P-12 | `capabilities.toml` ist einzige Quelle für Ring und Reifegrad |
| P-24 | **Löschkosten proportional zur lokalen Nachbarschaft, nicht zur Graphgröße** |
| P-26 | Kein `tokio` in Ring 0 |
| P-28 | Determinismus; einzige Ausnahme Schlüssel-/Salt-Material |
| INV-TENANT-1 | `TenantId::try_new(0)` → Fehler; `0` ist `SYSTEM` reserviert; **kein `Default` für `TenantId`** |
| INV-DELETION-1 | Ein Löschnachweis wird ausschließlich **nach** physischer Bereinigung erzeugt |
| INV-DELETION-2 | Nach Löschung mit Graph-Reparatur existiert kein Zeiger mehr auf die gelöschte ID |
| INV-DURABILITY-RING | `MemoryOnly` ist inkompatibel mit Löschnachweis/Ring `Sovereign` |
| INV-PERF-PROFILE-1 | `BareMetal`/`Balanced` sind inkompatibel mit Löschnachweis |
| INV-KV-DELETE-1 | Löschnachweis auf KV-Seite nur mit `CryptoShred` |
| INV-COLLECTION-PROFILE-1/2 | Aktiver Nachweis erzwingt `CryptoShred`; Presets bleiben konsistent |
| INV-WAL-LEGACY-KEY-1 | Legacy-Schlüssel-Fallback nie implizit aktiv |
| INV-WAL-TRUNCATION-1 | Die im Manifest gespeicherte High-Water-Mark schützt vor WAL-Abschneiden |
| INV-MVCC-SSI-1 | Read-Set-Tracking über alle Commits (Phantomschutz über Präfixe) |
| INV-COMPACTION-ADAPTIVE-1 | Compaction-Planung ist workload-adaptiv; Tombstones nur entfernen, wenn kein aktiver Snapshot sie referenziert |
| INV-CALIBRATION-CONFORMAL-1 | Conformal-Kalibrierung mit adaptivem Schwellenwert |
| INV-DEDUP-TRANSITIVITY-1 | Transitivitäts-Veto bei Verschmelzungskandidaten |
| INV-PID-ANTIWINDUP-1 | Integralterm geklemmt auf `MAX_INTEGRAL = 10.0` |
| INV-EGRESS-AUDIT-1 | Jede Egress-Entscheidung wird protokolliert |
| INV-MCP-CLASSIFY-1 | Jedes gelistete MCP-Werkzeug hat eine explizite Kategorie (Kap. 11.5) |
| INV-CHECKPOINT-DETERMINISM-1 | Checkpoints nutzen ausschließlich den `Clock`-Port |
| INV-VAULT-1/2/3 | `VolatileContextVault` nutzt `mlock`, Zeroize beim Verwerfen, keine Swap-Persistenz |
| INV-CLM-SCRATCHPAD-1 | Ein Scratchpad-Reset invalidiert nur den zugehörigen KV-Cache-Zweig, nie den gepinnten Basiskontext |
| INV-CLM-SCRATCHPAD-2 | Jede Scratchpad-Änderung erzeugt einen Audit-Eintrag |
| VETO-F02 | Kein partielles HNSW-Rewiring außer Tombstone-Pruning |
| VETO-F10 | Mandanten-/Roboter-Grenzen sind absolut; keine übergreifenden Datenflüsse |
| Snapshot-Prinzip | Alle Signale einer Anfrage lesen denselben `CommitSeq` |
| Fail-closed | Default bei SSI-Pruning, Sandbox-Kategorisierung, Egress-Timeout, Egress-Indexausfall |

### 3.3 Neue Robotik-Invarianten [E]

| Kürzel | Invariante |
|---|---|
| **INV-ROB-1** | **Keine Aktorik:** Contextra erzeugt nie Steuerbefehle. Es liefert Daten; die Steuerebene entscheidet. Kein Gedächtnisinhalt darf ohne Prüfung durch die Steuerebene eine Aktion auslösen. |
| **INV-ROB-2** | **Nie blockieren:** Schreib- und Lese-Aufrufe aus der Steuerebene sind deadline-gebunden und lock-frei aus Sicht des Aufrufers (Warteschlange mit Obergrenze). |
| **INV-ROB-3** | **Herkunft Pflicht:** Jede Erinnerung trägt `source_kind`, `source_id`, `observed_at` (Weltzeit), `recorded_at` (Systemzeit/Commit), `trust`. Eine Erinnerung ohne Herkunft wird abgelehnt. |
| **INV-ROB-4** | **Vertrauensgrenze:** Wahrnehmungsbasierte Erinnerungen (`trust = Perceived`) werden nie automatisch zu faktischem Wissen (`trust = Verified`) hochgestuft, nur durch unabhängige Bestätigung oder menschliche Freigabe. |
| **INV-ROB-5** | **Monotone Zeit:** Sequenz und Decay nutzen die monotone Roboter-Uhr; Wanduhr-Sprünge (NTP, Batteriewechsel) dürfen Reihenfolge und Vergessen nicht verfälschen. |
| **INV-ROB-6** | **Festes Budget:** Jede Hintergrundaufgabe hat ein RAM-, CPU- und Energiebudget und ist unterbrechbar (Checkpoint-fähig). |
| **INV-ROB-7** | **Sicherheitsrelevante Einträge sind pinnbar:** Als `Pinned` markierte Erinnerungen (Sicherheitsregeln, Kalibrierdaten, Hausregeln) unterliegen weder Decay noch Verdichtung noch automatischem Löschen — nur explizitem, protokolliertem Löschen. |
| **INV-ROB-8** | **Schattenpflicht:** Adaptive Algorithmen beeinflussen Produktivergebnisse erst nach bestandenem Gate (Kap. 15); bis dahin laufen sie nur parallel und protokollieren Abweichungen. |

---

## 4. Datenmodell

### 4.1 Identität und Adressierung [V]

| Element | Definition |
|---|---|
| `TenantId` | Harte Trennungsgrenze. `0` = `SYSTEM` (reserviert). Im Robotikbetrieb: eine Roboter-Instanz oder ein Kunde. Kryptografische Trennung erfolgt durch **ein eigenes Store-Verzeichnis und einen eigenen Schlüssel je Mandant**. |
| `CollectionId` / `CollectionName` | Benannter Gedächtnisbereich. Namen dürfen nicht mit `_` beginnen. Deserialisierung validiert und kanonisiert (kein direkt abgeleitetes `Deserialize`). |
| `GenerationId` | Version einer Collection nach Re-Embedding oder Format-Umbau. |
| `ChunkSlot(u32)` | Dichter Index je `(TenantId, CollectionId, GenerationId)`. Vektor-, Text- und Sichtbarkeitsdaten sind über den Slot verbunden. |
| `CommitSeq` | Monoton steigende Commit-Nummer (atomar, global je Store). Einziges Ordnungsprinzip für Sichtbarkeit. |
| `DocId` | Aus BLAKE3 abgeleitet. Standard 64 Bit; Option 128 Bit. **Es gibt genau einen `DocId`-Typ im Workspace** (in `contextra-types`). Kollision ist ein Fehler, nie stilles Überschreiben. |
| Surrogat-Token | Mindestens 64 Bit. |

**Sichtbarkeitstabelle (`VisTable`):** Je Slot `ins_seq` (Einfüge-Seq) und `ret_seq` (Retire-Seq). Ein Slot ist bei Snapshot `s` sichtbar, wenn `ins_seq ≤ s < ret_seq`. `delete` setzt `ret_seq`; Bytes bleiben bis `erase`/Compaction.

**Reservierte Schlüssel-Präfixe** (für Nutzerdaten gesperrt): `__col:`, `__col_idx:`, `__meta:`, `__rel:`, `__graph:entity:`, `__graph:edge:`, `__graph:community:`, `__graph:hyperedge:`, `__graph:hyperedge_by_entity:`, `__graph:cascade_queue:`, `dlq:`.

### 4.2 Zeitmodell (bi-temporal) [V]/[E]

Contextra führt drei Zeitachsen:

| Achse | Bedeutung | Quelle |
|---|---|---|
| **Transaktionszeit** | „Wann hat das System es gelernt?“ | `CommitSeq` (kein Wanduhr-Bezug) |
| **Weltzeit** | „Wann war es in der realen Welt wahr?“ | `observed_at`, `business_valid_from/to` |
| **Roboter-Uhr** [E] | Monotone Missionszeit zur Ordnung von Ereignissen ohne verlässliche Wanduhr | `mono_ns` seit Start + `boot_id` |

- Intervalle sind halboffen `[valid_from, valid_until)`.
- `ValidityWindow{tx_valid_from, tx_valid_to, business_valid_from, business_valid_to}`: Ein leeres Fenster bedeutet „gilt immer“ (bewusstes Fail-Open für Altbestände). Die Prüfung ist ein UND aus Systemzeit und Weltzeit und wirkt **nach** der Fusion.
- Ablauf (`TTL`) ist **sequenzbasiert** (`__expires_at_seq`), nicht nanosekundenbasiert.
- **Wanduhr-Sprünge** [E]: Hat der Roboter keine verlässliche Wanduhr (Kaltstart ohne NTP), wird `observed_at` als `{boot_id, mono_ns}` gespeichert und bei späterer Zeitsynchronisation über eine Korrekturtabelle `boot_id → wall_offset` rückwirkend aufgelöst. Decay und Reihenfolge nutzen nie die Wanduhr (INV-ROB-5).

### 4.3 Gedächtnistypen und Zerfall [V] (Basis) / [W] (Controller)

```
MemoryType ∈ { Episodic, Semantic, Procedural, Working }
```

| Typ | Inhalt beim Roboter | Standard-Decay | Beispiel |
|---|---|---|---|
| **Episodic** | Erlebtes: Ereignisse, Beobachtungen, Dialoge, Aktionsergebnisse | `Exponential{half_life_tx: 10_000}` | „14:02 Schraubenschlüssel auf Werkbank B gelegt“ |
| **Semantic** | Verdichtetes, stabiles Wissen: Fakten, Karten, Personen, Regeln | `None` | „Werkzeugschrank steht in Raum 3“ |
| **Procedural** | Fähigkeiten und Abläufe, die sich bewährt haben | `StepFloor{access_count_floor: 50}` | „Greifstrategie für runde Objekte“ |
| **Working** | Kurzzeitkontext der laufenden Aufgabe | `Exponential{half_life_tx: 500}`, `default_ttl_tx = 50_000` | „aktuelles Teilziel“ |

**Decay-Formel (verbindlich, deterministisch):**

```
elapsed = now_tx − created_at_tx
falls now_tx < created_at_tx oder elapsed = 0  → factor = 1.0
None                                           → factor = 1.0
Exponential{h}                                 → h = 0 ? 0.0 : 0.5 ^ (elapsed / h)
StepFloor{floor}                               → elapsed < floor ? 1.0 : 0.5
WallClockExponential{h_s}                      → 0.5 ^ (elapsed_sekunden / h_s)   (einzige Wanduhr-Variante)
Ergebnis: NaN/∞ → 0.0, sonst auf [0,1] geklemmt
```

- `DECAY_DELETION_THRESHOLD = 0.05`: Faktor darunter = „vergessen“ → Kandidat für Löschung (nur wenn nicht `Pinned`, siehe INV-ROB-7).
- `LinkRelation ∈ {Elaborates, Contradicts, Supersedes, References}` (Zettelkasten-Relationen zwischen Erinnerungen).
- `importance ∈ [0,1]`; `NaN → 0.0`.
- **Adaptive Decay** (Kap. 8.2): `AdaptiveDecayController` mit `kappa = 2.0`, `base_half_life_tx = 10_000`, `eviction_threshold = 0.01`.

### 4.4 Robotik-Beobachtungsschema [E]

Der Roboter speichert **keine Rohsensorströme**, sondern **Beobachtungen**: kurze, strukturierte Zusammenfassungen mit optionalem Embedding. (Rohdaten gehören in ein Log der Steuerebene.)

```
Observation {
  // Herkunft (Pflicht, INV-ROB-3)
  source_kind : Sensor | Action | Outcome | Dialog | Event | Self | Human | Import
  source_id   : String          // z. B. "lidar_front", "arm_controller", "user:anna"
  robot_id    : String
  mission_id  : Option<String>
  step        : Option<u64>

  // Zeit (Pflicht)
  observed_at : { wall: Option<UnixNs>, boot_id: u64, mono_ns: u64 }

  // Ort (optional, für gefilterte Suche)
  place_id    : Option<String>  // z. B. "werkstatt_b"
  pose        : Option<{ frame: String, x: f32, y: f32, z: f32, qx, qy, qz, qw: f32 }>

  // Inhalt
  text        : String          // Kurzbeschreibung, ≤ 2 KiB empfohlen
  labels      : Vec<String>     // normalisierte Etiketten (Objekt, Aktion, Person)
  entities    : Vec<EntityRef>  // Verweise für den Graphen (Kap. 7)
  embedding   : Option<Vec<f32>>

  // Bewertung
  confidence  : f32             // Sensorsicherheit [0,1]
  trust       : Perceived | Verified | HumanProvided | System   // INV-ROB-4
  importance  : f32             // [0,1], siehe 4.6
  memory_type : MemoryType
  pinned      : bool            // INV-ROB-7
  tags        : Vec<String>
}
```

**Filterbare Felder** (für ACORN/Hard-Scope): `place_id`, `robot_id`, `mission_id`, `source_kind`, `trust`, `memory_type`, `observed_at`-Bereich, `tags`, `pinned`.

### 4.5 Collections eines Roboters [E]

| Collection | Inhalt | Typ-Standard | Index |
|---|---|---|---|
| `episodes` | Erlebtes, Beobachtungen | Episodic | Text, Vektor, Graph |
| `world` | Karten-/Objekt-/Personenwissen | Semantic | Text, Vektor, Graph |
| `skills` | Abläufe, Erfolgsprofile | Procedural | Text, Graph |
| `dialog` | Gespräche, Nutzerwünsche | Episodic | Text, Vektor |
| `rules` | Hausregeln, Sicherheitsvorgaben | Semantic, `pinned` | Text |
| `scratch` | Arbeitskontext der Mission | Working | RAM-Tresor, kein Index |

### 4.6 Schreibzulassung, Priorität und Habituation [E][P]

Weil der Roboter weit mehr wahrnimmt als sinnvoll gespeichert werden kann, gilt eine Zulassungskette **vor** dem Commit:

1. **Priorität** (bestimmt Verwerfungsreihenfolge bei voller Warteschlange; niedrigste zuerst verwerfen):
   `P0 Sicherheitsereignis > P1 Aufgabenergebnis > P2 Beobachtung > P3 Telemetrie`.
   P0 wird nie verworfen (eigene reservierte Warteschlangenhälfte).
2. **Habituation (Neuheitsfilter):** Ist `max_cosine(neu, letzte N Episoden gleichen Ortes) ≥ 0,97` und liegt die Zeit seit dem letzten ähnlichen Eintrag unter `T_habit` (Startwert 60 s), wird nicht neu gespeichert, sondern der vorhandene Eintrag erhält `repeat_count += 1` und `last_seen`.
3. **Wichtigkeitsberechnung (Startwerte):**
   ```
   importance = clamp( 0.35·surprise + 0.30·outcome + 0.20·human_flag + 0.15·safety , 0, 1 )
   surprise   = 1 − max_cosine(neu, Nachbarschaft)     // Neuheit
   outcome    = 1.0 bei Fehlschlag/Erfolg einer Aufgabe, sonst 0.0
   human_flag = 1.0 bei expliziter Nutzeraussage ("merk dir das")
   safety     = 1.0 bei Sicherheitsereignis
   ```
4. **Ratenbegrenzung** je Quelle (Token-Bucket); überschrittene Beobachtungen zählen in `dropped_by_rate` und werden gemeldet.
5. **Deduplikation** exakter Duplikate über `BLAKE3(text ‖ place ‖ source)`.

Alle Parameter sind **[P]** und müssen an realen Logs kalibriert werden (Kap. 15).

### 4.7 Harte Grenzen [V]

| Konstante | Wert |
|---|---|
| `MAX_SEARCH_K` | 1.000 (jede Suche wird auf `k ≤ 1000` gekappt) |
| `MAX_TEXT_BYTES` | 10 MiB je Text |
| `MAX_STAGED_TRANSACTIONS` | 10.000 |
| `MAX_VISITED_NODES` (Graph-BFS) | 10.000 |
| Hyperkanten-Teilnehmer | ≤ 64 |

---

## 5. Speicher-Engine (`contextra-store`)

Die Speicher-Engine ist der **Kern des Produkts**. Sie ist unabhängig von allen adaptiven Algorithmen voll funktionsfähig.

### 5.1 Schreibpfad und Commit-Modell [V]

```
Client → TxBuffer (Staging) → Group-Commit → MFW5-WAL → MemTable → SSTable/CSG2 → Compaction
```

- Der Engine-Schreibweg läuft **ausschließlich** über `LsmStorage::submit_commit`. Ein Commit = **ein** `MFW5`-WAL-Frame mit atomarer `CommitSeq`, `ChunkSlot`-Vergabe, `VisTable`-Einträgen und `CSG2`-Segmenten.
- **Group-Commit:** Mehrere gleichzeitige Commits teilen sich einen `fsync`. Ziel: **≤ 1 `fsync` je Commit-Stapel**. Fenster: `batch_window_micros = 100`, `group_commit_window_micros` je Profil (Kap. 2.5). Der Commit-Mutex wird **vor Abschluss der Platten-I/O** freigegeben (verhindert Leader-Blockaden).
- **Durability-Modi:** `Synced` (Standard: `fsync` pro Gruppe), `Buffered` (kein `fsync`, nur Prozessabsturz-sicher), `MemoryOnly` (kein WAL).

### 5.2 Dateiformate (`STORE_FORMAT = 7`) [V]

| Format | Zweck | Eigenschaften |
|---|---|---|
| **`MFW5`** (WAL v1) | Schreib-Journal | 24-Byte-Header, Sync-Marke `0xC7F5_A5C7`, **1-MiB-Null-Vorabfüllung** (`sync_data` im vorgefüllten Bereich, `sync_all` nur bei Wachstum), CRC-32 je Frame |
| **`ACT6`** | Aktor-Snapshot | CRC-32-geprüft, versiegelt als `CSB1` |
| **`CSG2` v2** | Segmente für `Vector`/`Text`/`Vis` | 64-Byte-Header, `CSGE`-Ende, AEAD-Flag, feste Vektor-Layouts |
| **`CSB1`** | Versiegelter Blob | 33-Byte-Header + AES-256-GCM-SIV, HKDF-Unterschlüssel je `BlobClass` (`ActorState`, `TimeIndex`) |
| **SSTable V5** | Sortierte Tabelle | 55-Byte-Trailer, Magic `MFSX`, `bloom_hash_id` (`Xxh3_128` Standard) |
| `keys.hdr` (`CKH1`) | Schlüsselkopf | Argon2id-KEK umhüllt das Store-DEK |
| `install.key` | 32 Zufallsbytes | Rahmung des Kontext-Packers (Kap. 6.12) |
| `RESERVE` | Vorabreservierter Platz | Löschfähigkeit bei vollem Datenträger (R-10) |

Altbestände einer früheren Formatversion werden **rein lesend** mit `UnsupportedStoreVersion` abgelehnt.

### 5.3 Wiederherstellung nach Absturz oder Stromausfall [V]

Beim Öffnen klassifiziert die Recovery das WAL-Ende:

| Zustand | Bedeutung | Reaktion |
|---|---|---|
| `CleanEof` | Sauberes Ende | Weiter |
| `Torn` | Abgerissener letzter Frame (Strom weg mitten im Schreiben) | Auf letzten vollständigen Frame kürzen |
| `Ambiguous` | Ende nicht eindeutig | Nach `WalTailPolicy`: `Fail` oder `Quarantine` (Segment beiseitelegen, melden) |
| `Corrupt` | Prüfsummenfehler in der Mitte | `WalCorruption`, kein stilles Überspringen |

Zusätzlich:
- **Manifest** (`MFMN`) ist einzige Wahrheit über den Dateizustand. Einträge: `Add`, `Remove`, `RollbackComplete`, `Replace`, `WalCheckpoint`. `extract_high_water_mark()` schützt vor WAL-Abschneiden (INV-WAL-TRUNCATION-1).
- **Schutz vor SSTable-Wiederauferstehung:** Eine gelöschte SSTable darf nach einem Absturz nicht wieder auftauchen. Das Manifest führt Entfernungen vor der Dateilöschung.
- **Open-Inventur:** Überholte WAL-Segmente werden beim Öffnen entfernt, Quarantäne gemeldet.
- `Wal::recover_from_poison`: kontrollierte Wiederherstellung nach `fsync`-Fehler (statt Prozessabbruch), nur mit expliziter Freigabe.
- `DirLock`: Exklusivsperre des Verzeichnisses gegen paralleles Öffnen durch zwei Prozesse.

**Pflichtprüfung für Roboter [E]:** Ein Stromausfall-Test (`CrashVfs`/Fehlerinjektion) bricht den Schreibvorgang an **jedem** Byte-Offset eines Commits ab und prüft nach dem Neustart: (a) Store öffnet, (b) alle bestätigten Commits sind da, (c) kein unbestätigter Commit ist halb sichtbar, (d) Indizes stimmen mit dem Store überein. Dieser Test ist Release-Gate.

### 5.4 Compaction [V]

LSM-Tiering mit workload-adaptiver Planung.

| Parameter | Wert |
|---|---|
| `min_sstables_per_tier` | 4 |
| `size_ratio` | 4,0 |
| `check_interval` | 30 s |
| `max_memory_bytes` | 128 MiB |
| `max_peak_memory_bytes` | 256 MiB |
| `max_backpressure_wait` | 30 s |
| `max_io_bytes_per_second` | konfigurierbar (**Robotik: Pflicht, um Flash-Verschleiß und Latenz zu begrenzen**) |
| `adaptive_read_ratio_threshold` | konfigurierbar |

`CostBasedAdaptivePlanner` wählt je nach Lese-/Schreibverhältnis (ohne Wanduhr): `WriteOptimizedSTCS`, `ReadOptimizedAggressive` oder `Balanced`. Tombstones werden nur entfernt, wenn kein aktiver Snapshot sie referenziert (`validate_tombstone_safety`).

**Merge-Operator [Z]:** Ein einfacher Rust-`MergeOperator`-Trait ist vorhanden [V]. Die WASM-isolierte Variante ist optional: rein (kein I/O, keine Uhr, kein Zufall), `max_fuel = 10.000.000`, Wall-Clock-Timeout; bei `FuelExhausted` bleiben **beide** Versionen erhalten (Fail-Safe).

### 5.5 Backpressure [V]

`SystemPressureMonitor` aggregiert Speicherbudget-Auslastung, Blocking-Pool-Last und WAL-Queue-Tiefe zu `PressureLevel ∈ {Normal, Elevated, Critical}` (WAL-Queue-Schwellen 100 / 500).

| Level | Reaktion der Gedächtnisebene [E] |
|---|---|
| Normal | Alles aktiv |
| Elevated | Reflexion pausieren; Rerank-Pool verkleinern; niedrige Prioritäten (P3) verwerfen |
| Critical | Suche auf BM25-only degradieren; nur P0/P1 schreiben; Compaction drosseln; Alarm an Steuerebene |

### 5.6 MVCC und Serializable Snapshot Isolation [V]

- `SequenceLog` vergibt monoton steigende `seq`. `SnapshotGuard` hält Lese-Snapshots; nach `DEFAULT_MAX_PIN_DURATION = 300 s` Diagnosewarnung; `max_pin_duration` ist je Pin einstellbar (verhindert hängende Agenten-Transaktionen).
- `TxBuffer`: `DEFAULT_SHARD_COUNT 64`, `max_active_tx 64`, `tx_timeout 30 s`, `max_ops_per_tx 10_000`, `max_read_set_keys 100_000`, `max_tx_staged_bytes 16 MiB`, `max_total_staged_bytes 256 MiB`. Atomare Prüfung `is_key_staged_for_tx` verhindert Check-then-Act-Rennen bei `put_if_absent`.
- `ReadSet` erfasst Schlüssel **und Bereichspräfixe** (Phantomschutz). `SequenceLogSsiValidator` erkennt Write-Skew; `DEFAULT_MAX_TRACKED_COMMIT_KEYS = 1_000_000`.
- **Kapazitätsverhalten (kein Totalausfall):** Bei ≥ 80 % Füllung werden Einzelschlüssel je Seq-Bucket zu **Präfix- oder Bloom-Zusammenfassungen** verdichtet (`coarsen_keys_to_prefixes`, `merge_adjacent_buckets`). Nur **falsch-positive** Konflikte sind zulässig, nie falsch-negative.
- **Fail-closed:** Lesezugriff mit `snapshot_seq < pruned_through` wird abgelehnt.
- Diagnose: `diagnose_pruning_blocker` nennt den Snapshot/Pin, der das Pruning blockiert; `longest_active_pin` identifiziert vergessene Guards; `reap_orphans_bounded` räumt verwaiste Transaktionen mit Obergrenze auf.

### 5.7 Lesepfad und Cache [V]/[Z]

- **Standard-Lesepfad für Release 1.0: `pread` + budgetierter S3-FIFO-Block-Cache.** `mmap` ist **nicht** Default (verhindert Unlink-Probleme beim physischen Löschen unter Windows, `SIGBUS` bei Datenträgerfehlern und ungezählten RSS).
- `SIEVE`-Cache als alternatives Backend (Verdrängung ohne Verschiebung beim Treffer; robust gegen lange Scans), separat aktivierbar. [V]
- Block-Cache-Budget zählt in `max_ram_mb` des Profils.

### 5.8 Flash- und Energieschutz [E][P]

Roboter nutzen eMMC/SD/SSD mit begrenzter Schreiblebensdauer.

- **Schreibverstärkung messen:** Metrik `bytes_written_physical / bytes_written_logical`; Alarmwert Startwert > 8.
- **Drosselung:** `max_io_bytes_per_second` für Compaction; Compaction bevorzugt Ladephasen (`power_state = Charging`) und Leerlauf.
- **Batch statt Einzelcommit:** Beobachtungen aus P2/P3 werden zu Gruppen von ≥ 16 oder ≤ 500 ms Wartezeit zusammengefasst.
- **WAL-Vorabfüllung** (1 MiB Null-Füllung) reduziert Metadaten-Schreibvorgänge.
- Bei Akku < `battery_low` (Startwert 15 %) werden Reflexion und Compaction angehalten, WAL wird auf `Synced` gehalten und ein sauberer `close()` vorbereitet.

### 5.9 Formatschnitt `store_format = 8` (vor Release 1.0, genau einmal) [Z]

Gebündelt, mit Migrationspflicht danach:
1. **Tombstone-Manifest:** Quellendatensatz (`aktiv | retired | purged`), damit `erase` auch nach normalem `delete` alle Slots findet.
2. **Verschlüsselte SSTable-Metadaten:** Schlüsselgrenzen bei aktivierter Verschlüsselung nicht mehr im Klartext.
3. **Optional: zwei Manifest-Generationen** für Dateisysteme ohne atomares `rename`.

---

## 6. Hybrid-Retrieval: Vektor, Text, Fusion, Kalibrierung

Retrieval kombiniert bis zu drei Signale (Vektor, Text, Graph) und optional ein viertes (gelerntes Sparse-Signal, Kap. 6.11). **Jedes Signal ist einzeln abschaltbar. BM25 allein ist ein vollwertiger Betriebsmodus** (Degradation bei fehlendem Embedder oder Überlast).

### 6.1 Vektorindex `contextra-vector`

#### 6.1.1 HNSW (Hierarchical Navigable Small World) [V]

**Prinzip.** Ein mehrschichtiger Nachbarschaftsgraph: obere Schichten sind dünn („Autobahnen“), die unterste Schicht enthält alle Knoten. Die Suche steigt von oben ein, springt grob in die richtige Region und verfeinert unten. Erwartete Suchkomplexität ≈ O(log N), Preis: RAM.

| Parameter | Wert |
|---|---|
| `dimension` | Robotik-Standard **384** (Bibliothek-Standard 1536, Engine-Standard 768; immer pro Collection fest) |
| `max_elements` | 1.000.000 |
| `m` | 16 (Nachbarn pro Knoten auf Schichten > 0; Schicht 0 hat `2·m = 32`) |
| `ef_construction` | 200 |
| `ef_search` | 64 |
| Metrik | `Cosine` (zusätzlich `Euclidean`, `DotProduct`); **eine** kanonische `DistanceMetric` im Workspace (`contextra-types`) |
| `quantize` | `false` (Standard) |
| Eingabeprüfung | NaN, ±∞ und Nullvektoren werden abgelehnt |

- **Schichtzuweisung:** `level = ⌊ −ln(U) · mL ⌋` mit `mL = 1/ln(m)`; `U` kommt aus dem `Rng`-Port (deterministisch). [Z] (heute uneinheitlich belegt, MUSS vor Release vereinheitlicht sein.)
- **SIMD:** AVX2, AVX-512, NEON, WASM-SIMD128, Scalar; Laufzeit-Dispatch. Ergebnisse dürfen sich zwischen Kernen nur innerhalb definierter Rundungstoleranz unterscheiden; Differenztests sind Pflicht.
- **Hot/Cold-Split:** `HnswHotCore` (Einstiegspunkt, Metriksenke, Layer-Seed) getrennt von `HnswColdCore` (Graphrohdaten) für Cache-Lokalität.
- **Arena:** `HnswArena` vergibt Knotenplätze wieder, `BacklinkTable` hält Rückkanten für O(1)-Nachbarupdates bei Löschung; `try_relink_pruned_neighbors` repariert nach Degree-Pruning.
- **Löschung:** Soft-Delete. `VectorDeleteMode ∈ {SynchronousRepair, BackgroundRepair (Standard)}`. Die Nachbarschaftsreparatur liefert `GraphRepairAttestation{doc_id, verified_no_ghost_pointers, attested_at}`, die in den Löschnachweis eingeht (INV-DELETION-2).
- **Rebuild:** Auslöser `HNSW_REBUILD_DELETION_RATIO = 0,10` (bzw. `rebuild_threshold = 0,90` als Ladefaktor-Variante). Zweiphasig: (1) Snapshot und Neubau **außerhalb** des Schreib-Locks, (2) kurzer Merge-and-Swap unter `RebuildGuard`. Atomarer Core-Tausch.
- **Partielles Rewiring: gesperrt (VETO-F02).** Erlaubt ist nur Tombstone-Pruning. Eine Region-Rebuild-Heuristik (`TraversalTracker`, Ringpuffer über zuletzt besuchte Knoten; `find_oversaturated_regions`) darf Messdaten liefern, aber keine Umverdrahtung auslösen, bis eine Freigabe mit Messung vorliegt.
- **Rechenpool:** Ein dedizierter `ComputePool` (getrennt vom Async-Blocking-Pool) führt Distanzberechnungen aus, damit hohe Suchlast die Laufzeitumgebung nicht sättigt.

**Speicherbedarf (Formel):**
```
RAM_HNSW ≈ N · ( d · 4 B  +  2·m · 4 B ) · 1,05        (Vollpräzision)
Beispiel 100.000 × 384:   15,36e7 B Vektoren ≈ 146 MiB  + Graph 12,8e6 B ≈ 12 MiB   → ≈ 165 MiB
Beispiel 1.000.000 × 1536: ≈ 5,7 GiB Vektoren + 0,12 GiB Graph
```

#### 6.1.2 Adaptives `ef` [W]

Eine Zustandsmaschine (`AdaptiveEfStateMachine`) erweitert `ef` während einer Suche, solange sich die Top-k zwischen Runden noch ändern.

```
ef ← min_ef (16)
wiederhole:
   führe Suche mit ef aus → top_k
   falls Überlappung(top_k, top_k_vorher) ≥ stability_threshold  für convergence_window (2) Runden: stopp
   sonst ef ← min(ef · growth_factor (1,5), max_ef (256))
```
Parameter: `min_ef 16`, `max_ef 256`, `growth_factor 1,5`, `convergence_window 2`, `stability_threshold 1,0` (identische Top-k). Nutzen für Roboter: einfache Anfragen bleiben billig, schwierige bekommen mehr Aufwand, **innerhalb der Deadline** (Anytime).

#### 6.1.3 Quantisierung

**SQ8 (Scalar Quantization, 8 Bit)** [V]. Jede Dimension wird von `f32` auf `u8` abgebildet.
```
lo_j, hi_j = Perzentile 0,005 und 0,995 der Dimension j (aus Stichprobe)
code_j = round( 255 · clamp( (x_j − lo_j) / (hi_j − lo_j), 0, 1 ) )
```
- Rekalibrierung nach 10.000 neuen Samples; Drift-Schwelle 0,10 (relative Verschiebung von `lo/hi`), darüber → Neu-Quantisierung im Hintergrund.
- Speicher ≈ **4× kleiner**. Der exakte Rerank der besten Kandidaten erfolgt mit Vollpräzision.

**RaBitQ (1- bis 4-Bit)** [W]. Idee: Vektor normalisieren, mit einer zufälligen orthogonalen Matrix rotieren, dann je Dimension nur das Vorzeichen (1 Bit) speichern; der Abstand wird aus Hamming-artigen Operationen **mit mathematisch begrenztem Fehler** geschätzt (Fehler fällt mit der Dimension). 1 Bit/Dim ⇒ bis zu 32× kompakter (384 Bit = 48 B statt 1536 B).
- Feature `experimental-rabitq`, Default aus.
- **Rückholbedingung (Gate G3):** Kalibrierung dokumentiert **und** gegen Recall@10 auf realem Roboterkorpus gemessen: Verlust ≤ 0,01 Recall@10 nach exaktem Rerank der besten `ef`-Kandidaten, bei ≥ 4× RAM-Ersparnis gegenüber SQ8-Variante. Rotationsmatrix-Seed aus `Rng`-Port, mit dem Index persistiert.

#### 6.1.4 DiskANN (Vamana) für große Gedächtnisse [W]

Wenn der Bestand über 100.000 bis zu Millionen Erinnerungen wächst, passt HNSW nicht mehr in den RAM. DiskANN hält einen **Vamana-Graphen** und komprimierte Codes im RAM, Vollpräzisionsvektoren und Nachbarlisten auf SSD (sektorausgerichtet).

| Parameter | Wert |
|---|---|
| `max_degree` | 64 |
| `beam_width` | 8 |
| `sector_size` | 4096 |
| `memory_budget` | 128 MiB (Robotik-Edge-Standard) |
| `dimension` | konfigurierbar (Beispiel 128) |
| Fallback | `DiskAnnFallbackPolicy ∈ {UseHnswOnFailure, FailFast}`; `init_hnsw_fallback` baut bei korrupter Persistenz/Konfigurationsmismatch automatisch eine HNSW-Instanz |

- **Inkrementelles Wachstum:** `Pending-WAL` (neue Vektoren vor Graph-Integration, Wiederherstellung über `recover_pending_delta`) und `Tombstone-WAL` (Soft-Deletes, `prune_streaming`). Beide sind eigene, atomar geprüfte Spuren.
- **Mixed-Mode-Distanz:** Distanz zwischen RAM-residentem und nur per Platte verfügbarem Vektor im selben Suchlauf (`get_dist_mixed`).
- **Gate:** Aktivierung erst, wenn der Referenztest bei Ziel-N den HNSW-Speicherbedarf über `max_ram_mb` hebt **und** DiskANN-Latenz p95 ≤ Zielwert (Kap. 15) einhält.

#### 6.1.5 Alternative „SQ8 im RAM + Vollpräzision auf SSD" [Z]

Diese Betriebsart ersetzt „Layer 0 auf SSD“ (Layer 0 enthält alle Knoten). SQ8-Codes und Adjazenz liegen im RAM, Vollpräzisionsvektoren per read-only-Mapping oder `pread`. Traversierung läuft auf SQ8, die besten `ef` Kandidaten werden exakt neu bewertet, ein kleiner SIEVE-Hot-Set hält häufige Vektoren. **Das Ergebnis darf nicht vom Cache-Zustand abhängen.** Nur die Platzierung ändert sich, nicht die Verdrahtung (VETO-F02). Rechenbeispiel 1 Mio. × 1536: ≈ 1,7 GiB RAM statt ≈ 5,8 GiB.

#### 6.1.6 Flat-Modus (kleine Bestände)

Unter einer Schwelle ist exakte lineare Suche schneller und einfacher als HNSW. Die Schwelle ist ein **Byte-Budget** (nicht „20.000 Vektoren“): `FLAT_BYTE_BUDGET` Startwert **[P]** 16 MiB Vollpräzisionsvektoren. Darüber wird HNSW aufgebaut.

#### 6.1.7 ACORN — gefilterte Vektorsuche [V]

**Problem.** Fragt der Roboter „ähnlich wie dieses Werkzeug, aber **nur** aus Werkstatt B, letzte Woche“ und erfüllt nur 1 % der Daten den Filter, reißt bei normalem HNSW der Suchpfad ab, weil die Nachbarn herausgefiltert werden. Nachfilterung (erst suchen, dann filtern) liefert zu wenige Treffer; Vorfilterung (erst filtern, dann suchen) zerstört die Graphstruktur.

**ACORN-γ.** Der Graph wird mit `m·γ` Nachbarn je Knoten gebaut (dichter). Zur Suchzeit wird der **Teilgraph der Knoten, die den Filter erfüllen,** durchsucht; fehlen davon Nachbarn, werden **zwei Hops** expandiert (Nachbarn der Nachbarn), sodass der gefilterte Teilgraph verbunden bleibt.

```
Suche(q, Filter φ, k, ef):
   einstiegspunkt ← nächster Knoten, der φ erfüllt (oder Brücke)
   kandidaten ← {einstiegspunkt}
   wiederhole bis keine Verbesserung:
        für jeden Kandidaten c:  nachbarn ← { n ∈ N(c) : φ(n) }
        falls |nachbarn| < m:    nachbarn ← nachbarn ∪ { n ∈ N(N(c)) : φ(n) }   // 2-Hop
        bewerte nachbarn, aktualisiere ef-Kandidatenliste
```
- **Wahl von γ:** ca. `1 / Selektivität`, nach oben begrenzt (Speicher wächst mit γ). Harte Scope-Grenzen (`ScopeConstraint{allowed_doc_ids, gamma}`) nutzen Standard-`gamma = 2`. Ein regulärer `.execute()` mit gesetztem Scope **schlägt fehl**; der Scope-Pfad hat eine eigene Ausführung.
- **Aktivierung:** Feature `experimental-predicate-augmented-search`; Gate G3: bei Selektivität < 5 % Recall@10 ≥ Nachfilter-Baseline + 0,05 **und** Latenz p95 ≤ 2× Baseline.
- **Referenzimplementierung:** Eine naive Vergleichsimplementierung (`naive_reference`) bleibt als Differenztest im Repository.
- **Adaptiver Overfetch** [Z]: Bleiben nach dem Filtern weniger als `k` Treffer, wird stufenweise nachgeladen `3·k → 6·k → 12·k` bis zu einer harten Scan-Obergrenze; Abbruch nur über deterministische Zähler. Abnahme: Ein Filter mit 1 % Selektivität liefert entweder `k` Treffer oder nachweislich **alle** vorhandenen.

### 6.2 Volltext `contextra-text` (BM25)

#### 6.2.1 Formel [V]

```
score(d, q) = Σ_{t ∈ q}  IDF(t) · ( tf(t,d) · (k1 + 1) ) / ( tf(t,d) + k1 · (1 − b + b · |d| / avgdl) )
IDF(t)      = ln( 1 + (N − df(t) + 0,5) / (df(t) + 0,5) )
k1 = 1,5     b = 0,75
```
- **BM25F** (Feld-gewichtet, z. B. Titel/Abschnittspfad/Text) hinter Feature `bm25f`; Default aus, bis ein gemessener Gewinn vorliegt.
- **Block-Max-WAND:** Posting-Listen sind in **64er-Blöcke** geteilt; je Block wird der maximal mögliche Beitrag gespeichert. Die Suche überspringt ganze Blöcke, wenn deren Maximalscore zusammen mit den übrigen Termen die aktuelle Top-k-Schwelle nicht mehr erreichen kann. Das Ergebnis ist **identisch** zur erschöpfenden Auswertung (nur schneller). Pflichttest: Score-Gleichstand an der Abbruchschwelle (Tie-Break nach aufsteigender ID).
- **MVCC-bewusst:** `search_at(query, k, seq)` lässt keine Terme aus späteren Revisionen durch (kein Term-Leak).
- Neuaufbau beim Öffnen aus den **gespeicherten Postings** (`CSG2`, `format8`-Codec), **nicht** durch erneutes Analysieren des Rohtexts. [Z]

#### 6.2.2 Analyzer und Sprache [V]/[E]

- **Deutsch:** Faltung `ß → ss`, Umlaut-Normalisierung, Kleinschreibung, Komposita-Zerlegung (`GermanCompoundSplitter`, dynamische Programmierung, Fugenelemente, Schutz von URLs/E-Mails). Beispiel „Datenschutzbeauftragter“ → `datenschutz`, `beauftragter`.
- **Englisch/Mehrsprachig** [E]: Robotikbetrieb ist oft zweisprachig. Analyzer-Wahl **pro Collection** und pro Feld; sprachabhängiges Stemming optional.
- **Kennungs-Tokenizer** [E]: Seriennummern, Fehlercodes, Topic-Namen, Frame-Namen (`base_link`, `E-4021`, `/arm/joint_3`) werden als **ganze Tokens und zusätzlich zerlegt** indiziert, damit exakte Treffer funktionieren.
- Domänenvokabulare (Wörterbücher für Fachbegriffe) sind erst bei produktiver Wörterbuchgröße freigegeben; Stichwortlisten-Stubs gelten als G0.

### 6.3 Graph-Signal

Details in Kapitel 7. Das Graph-Signal liefert Kandidaten über Verbindungen zu Ankerentitäten. **Fehlt eine Übereinstimmung der String-Schlüssel, bleibt das Signal leer — dies MUSS eine Warnung auslösen**, kein stilles Leerergebnis.

### 6.4 Fusion `contextra-rank`

#### 6.4.1 RRF (Reciprocal Rank Fusion) [V]

Drei Signale haben unvergleichbare Zahlenskalen. RRF ignoriert Rohwerte und nutzt nur Ränge.

```
score(d) = Σ_s  w_s / ( k + r_s(d) )          k = 60,   r_s(d) = Rang von d im Signal s (1-basiert)
```
- Nicht-positive oder nicht endliche Gewichte → Signal übersprungen; nicht endliche Teilscores zählen als 0.
- Jedes Ergebnis trägt Provenienz `SignalContribution{raw_score, rank, rrf_contribution}`.
- Fusion arbeitet auf `3·k` Kandidaten je Signal (Overfetch-Faktor 3), danach Kürzung auf `k`.

#### 6.4.2 DiBuD — Dynamic Budgeted RRF [W]

Statt alle Kandidaten aller Kanäle komplett zu holen, werden sie **schrittweise** gezogen und früh abgebrochen, sobald die Top-k mathematisch feststehen oder das Zugriffsbudget erschöpft ist.

```
Runde t: ziehe aus jedem Kanal s die nächsten Δ Kandidaten
   S_k      ← k-ter Score der aktuellen Rangliste
   U_unseen ← Σ_s  w_s / ( k_rrf + r_s_next )      // höchstmöglicher Score eines noch unbekannten Dokuments
   falls  S_k ≥ U_unseen:                 stopp  (Top-k sicher)
   falls  Zugriffe ≥ Budget oder Deadline: stopp  (Ergebnis mit Flag budget_exhausted)
```
Nutzen: spart Rechenzeit und Energie bei eindeutigen Anfragen. Gate G3: identische Top-10 wie volle RRF in ≥ 99 % der Anfragen bei ≥ 30 % weniger Kandidatenzugriffen.

#### 6.4.3 ScoreNormalized [V]

Min-Max-Normalisierung je Signal, dann `CombSUM`; bei degradiertem Signal Rückfall auf RRF. **Ziel [Z]:** Wahl je Signal (RRF vs. ScoreNormalized) und auch für `hybrid_search_with_strategy` verfügbar.

#### 6.4.4 Konvexkombination [Z]

`score = α · z(vektor) + (1 − α) · z(bm25)` mit z-normalisierten Scores, Startwert **α = 0,7 [P]**. Nur aktivieren, wenn gepaart gemessen besser als RRF (Kap. 15).

#### 6.4.5 Adaptive Gewichte (Replicator-Dynamik) [W]

Signalgewichte `w_s` folgen einer Replicator-Gleichung: Signale, die zu erfolgreichen Antworten beitragen, gewinnen Gewicht.
```
w_s ← w_s · exp( η · (reward_s − mean_reward) ),  danach  w ← w / Σ w
η = replicator_lr = 0,05     coherence_bonus_beta = 0,15
```
**Default aus** (`replicator_enabled = false`). Nur nach ausreichender Schattenphase (Kap. 9.7).

### 6.5 Kalibrierung und Vertrauenswert [V]/[W]

Ein Score `0,73` bedeutet nicht „73 % richtig“. Kalibrierung rechnet Scores in **Wahrscheinlichkeiten** um.

| Verfahren | Funktion |
|---|---|
| **Platt-Skalierung** | Sigmoid `P = 1 / (1 + exp(A·s + B))`, Parameter per Maximum-Likelihood |
| **Isotonische Regression (PAVA)** | Monotone Treppenfunktion, mit **Debounce** (Neuberechnung erst nach Mindestanzahl neuer Beobachtungen) |
| **Conformal Prediction (adaptiv)** | Schwellenwert mit formaler Abdeckungsgarantie, auch bei Verteilungsverschiebung; `γ = 0,02` (Lernrate des Schwellenwerts), `initial_threshold = 0,5` |

- `DriftStatus ∈ {Stable, DriftDetected, InsufficientData}` steuert Online-Kalibrierung mit Feedback-Schleife.
- **Vertrauensausgabe** [Z]: Jede Antwort enthält `confidence ∈ [0,1]` und `abstain: bool`. Liegt die kalibrierte Konfidenz unter `τ_abstain` (Startwert **[P]** 0,35), meldet Contextra „nicht sicher/nichts Verlässliches gefunden“, statt schwache Treffer als Wissen auszugeben. **Das ist für Roboter sicherheitsrelevant:** Ein Roboter, der „weiß, dass er es nicht weiß“, fragt nach, statt zu raten.
- **Score-Form-QPP** [Z]: Eine leichte Vorhersage der Anfragequalität aus der Form der Scoreverteilung (Abstand Top-1 zu Top-2, Entropie der Top-k) dient als billige Konfidenzschätzung (~ 2 ms) und Eingang für Multi-Step-Entscheidungen.

### 6.6 Normativer Ablauf der Hybridsuche [V]/[Z]

1. `k ← min(k, MAX_SEARCH_K)`.
2. **Pin-first:** Alle Signale lesen denselben gepinnten `CommitSeq`.
3. **Vektor-Signal** (wenn Query-Vektor ≠ 0): `3·k` Kandidaten; bei Filter über ACORN.
4. **Text-Signal** (wenn Text nicht leer): `3·k` Kandidaten, dann Hydration.
5. **Graph-Signal:** Anker aus `anchor_entities` oder implizit aus Text-Treffern (Kap. 7.6).
6. Fehlen alle Signale → leere Liste.
7. **Fusion** auf `3·k` Kandidaten (RRF/DiBuD), Kürzung auf `k`, Provenienz erhalten.
8. **Community-Boost** (Faktor 1,2) bei `same_community_as`, nach der Fusion.
9. **Nachgelagerte Filter:** bitemporaler Validity-Filter, `memory_type_filter`, `include_superseded = false`, `trust_min`, `filter_by_importance` (ohne Umordnung), harter Scope.
10. **Optionaler Rerank** (Kap. 6.9).
11. **Kalibrierung und Vertrauenswert.**
12. **Packer** (Kap. 6.10).

**Fehlersemantik (verbindlich).** Fällt ein einzelnes Signal aus, liefert die Suche **kein stilles Teilergebnis.** `QueryOptions::on_signal_failure ∈ {Fail (Standard), Degrade}`:
- `Fail`: Fehler mit Angabe des betroffenen Signals.
- `Degrade`: Teilergebnis mit Feld `degraded_signals: Vec<Signal>`.
Für Roboter ist im L1/L2-Betrieb **`Degrade` die Regel** (INV-ROB-2), jedoch immer mit gesetztem Flag.

### 6.7 Multi-Step-Retrieval [W]

Für komplexe Fragen („Warum ist die Werkstattlampe seit gestern aus?“) werden mehrere Runden ausgeführt.

| Parameter | Wert |
|---|---|
| `max_rounds` | 3 |
| `quality_threshold` | 0,5 |
| `min_quality_hits` | 2 |
| Latenzbudget | 100 ms (L2: bis 500 ms) |
| Steuerung | PID-Regler + Budget-Wächter |
| Zusammenführung | RRF über Runden |

```
Runde 1: Anfrage direkt.
   falls  #Treffer mit calibrated_score ≥ quality_threshold  ≥ min_quality_hits: fertig
Runde 2: Unterfragen/Entitäten aus Runde-1-Treffern ableiten (Graph-Nachbarn, Schlüsselbegriffe), erneut suchen.
Runde 3: wie 2, mit erweitertem Hop-Budget — nur wenn Deadline und PID-Pool es erlauben.
Ergebnis: RRF über alle Runden; Feld rounds_used, budget_exhausted.
```
Ein optionaler **Query-Rewriter** (kleines lokales Modell) kann Unterfragen auch für Vektor und Graph umformulieren; er ist **nicht** Default (Kap. 15, Gate).

### 6.8 Harte Suchgrenzen und bitemporaler Filter [V]

- `ScopeConstraint{allowed_doc_ids, gamma}`: harte Dokumentgrenze (z. B. „nur Erinnerungen der aktuellen Mission“). Wirkt über ACORN.
- `ValidityWindow` (Kap. 4.2) filtert nach der Fusion.
- **Roboter-Grenze (VETO-F10):** Mandanten-/Roboter-Grenzen sind absolut. Eine Anfrage sieht nie Daten eines anderen Mandanten.

### 6.9 Reranker (optional) [V]/[Z]

Ein Cross-Encoder bewertet (Anfrage, Kandidat)-Paare genauer als Embeddings.
- Pool: `clamp(multiplier·k, min, pid_pool)`, Grenzen **[50, 200]**; Modell lokal (z. B. `bge-reranker-base` als ONNX), `max_length 512`, `batch_size 8`, **Deadline 500 ms**.
- **Anytime-Rerank:** Läuft die Deadline ab, gelten die bis dahin bewerteten Kandidaten; der Rest wird in Fusionsreihenfolge angehängt.
- **Default aus** (Gate G3: nDCG@10-Gewinn ≥ +0,02 gepaart gemessen; Kap. 15). Auf Micro-Profilen **nie** aktiv.

### 6.10 Chunking, Kontextpräfix und Packer

#### 6.10.1 Chunker [Z]

- **Einziger Chunker** im Workspace (`contextra-ingest`). Sucheinheit ist der **Chunk** mit Quelle, Abschnittspfad (`heading_path`), Chunk-Index und optional Seite.
- Zielgröße **[P]** 150–250 Wörter, Überlappung bei überlangen Absätzen durch Gleitfenster; Codeblöcke und Tabellen werden nicht mittendrin getrennt.
- Der Abschnittspfad wird als Präfix **in den Embedding-Text** und BM25F-Feld aufgenommen.
- Für Roboterbeobachtungen (Kap. 4.4) ist die Beobachtung selbst der Chunk (kurz, ein Gedanke).

#### 6.10.2 Kontextuelles Chunk-Präfix [Z], nachrangig

Ein kleines lokales Modell kann vor dem Indizieren je Chunk ein 1–2-Satz-Präfix erzeugen (`max_document_chars 8000`, `max_prefix_tokens 80`, XML-Escaping gegen Prompt-Injection). **Nur für unstrukturierte Fließtexte** und nur nach gemessenem Gewinn; für saubere, strukturierte Daten kann es schaden. Kein Standard.

#### 6.10.3 Kontext-Packer (`recall`) [Z]

Baut aus den Treffern einen Kontextblock für ein Sprachmodell:
- Tokenschätzung `chars_per_token = 2,5` (konservativ für Deutsch/Kennungen).
- Jeder Treffer mit Quelle, Zeit, Vertrauensstufe.
- **Datenmarkierung gegen Prompt-Injection:** Treffer sind **untrusted Daten**. Jeder Block erhält eine inhaltsgebundene Marke `hex16(BLAKE3-keyed(install_key, Blocktext))`. Die Marke ist **inhaltsabhängig, nicht pro Anfrage zufällig**, damit das Präfix stabil bleibt und der KV-Cache (Kap. 10) trifft.
- **Präfixstabile Anordnung:** Stabiler Teil (Regeln, Systemkontext) zuerst, wechselnde Treffer danach (StableFirst).
- **Nachbar-Erweiterung** (`neighbor_expand`): benachbarte Chunks derselben Quelle bei Bedarf.
- **MMR** (Diversifizierung) nur **bedingt** (z. B. bei hoher Redundanz der Top-k), nicht pauschal.

### 6.11 Gelerntes Sparse-Signal (SPLADE) [Z], optional

Zweiter invertierter Index mit gelernten Termgewichten (quantisiert auf `u8`/`u16`), gleicher Block-Max-WAND, als **viertes** RRF-Signal. Voraussetzung: stabile lokale Modellanbindung, geeignetes Modell. Gate G3. Nicht in Micro/Edge.

### 6.12 Ressourcenziele (Referenzgerät) [Z]

Referenzgerät R1: 4 Kerne/8 Threads, 8–9,6 GiB RAM, ext4. Zielwerte bei 100.000 Chunks × 384 Dimensionen:

| Messgröße | Ziel | Pflicht |
|---|---|---|
| RSS | ≤ 512 MiB | ≤ 1 GiB |
| Kaltstart bis erste Suche | ≤ 2 s | ≤ 5 s |
| BM25 p50 / p95 | ≤ 10 ms / ≤ 30 ms | — |
| Median-Nutzlast Top-1 | < 2 KB | — |
| Recall (deutsche/zweisprachige Prüffixture, ≥ 50 Fragen) | ≥ 0,95 | — |
| `fsync` je Commit-Stapel | ≤ 1 | — |

Ein **Robotik-Referenzgerät** (z. B. Jetson-/ARM-Klasse) ist als R2 zu definieren, sobald ein Pilotpartner feststeht [E].

---

## 7. Weltmodell: der Wissensgraph (`contextra-graph`)

Der Graph beantwortet, was Vektor- und Textsuche nicht können: **Zusammenhänge** (Ursache → Wirkung, wer/was/wo/wann, „wie hängt A über B mit C zusammen“). Er ist das Weltmodell des Roboters. Im Standardbuild ist er **aus** (G1); er wird Default erst nach gemessenem Gewinn (Kap. 15).

### 7.1 Datenmodell

| Element | Felder |
|---|---|
| **Entity** | `id`, `kind` (Person, Objekt, Ort, Gerät, Aufgabe, Ereignis, Konzept), `name`, `attributes: BTreeMap<String, Value>` (**geordnet**, deterministisch), `source_doc_id` |
| **Binäre Kante** | `from`, `to`, `relation`, `weight`, `tx_valid_from/to`, `business_valid_from/to`, `source_doc_id` |
| **Hyperkante** | `id`, `predicate`, `participants: Vec<RoleBinding{role, entity}>` (2 … 64), `weight`, Gültigkeitsfenster wie Kante, `source_doc_id`, `child_edge_ids` |

**Hyperkanten** verbinden mehrere Beteiligte gleichzeitig mit festen Rollen — natürlich für Roboterereignisse:

```
Hyperkante  predicate = "PLATZIERT"
   AGENT    = roboter_01
   OBJEKT   = schraubenschluessel_12
   ORT      = werkbank_b
   ZEIT     = 14:02:11 (Weltzeit)
   ANLASS   = aufgabe_wartung_77
```
Eine binäre Kante könnte nur Paare darstellen und würde das Ereignis in fünf lose Einzelkanten zerlegen.

**Provenienz:** Jede Kante und Hyperkante trägt `source_doc_id`. Sie ist die Grundlage der Löschkaskade (7.12): Wird ein Quelldokument gelöscht, verschwinden alle daraus abgeleiteten Kanten.

### 7.2 Speicherstruktur [V]

- **CSR (Compressed Sparse Row):** Knoten und Kanten in zusammenhängenden Arrays (Offsets + Zielindizes + Gewichte), damit der Prozessor-Cache effizient arbeitet. Der gesamte Graph liegt im RAM.
- **Delta-Buffer:** Neue Kanten (`pending_edges`) und gelöschte (`tombstoned_edges`) werden zunächst getrennt gehalten; **asynchrone Compaction** mischt sie per **RCU-Snapshot-Tausch** in ein neues CSR. Leser sehen immer einen konsistenten Snapshot.
- **Persistenz:** Über die reservierten Schlüsselpräfixe (Kap. 4.1) im Store. **Kodieren und Anwenden sind getrennt**; Löschung wirkt bis auf die Platte. Serialisierung mit eigenem, deterministischem Kodierer (keine Abhängigkeit mit bekannter Sicherheitslücke).
- **Segmentstufen** [Z], nur bei belegter Rebuild-Last unter Schreiblast: `L0` = Delta-Buffer, `L1…L3` = unveränderliche Mini-CSR-Segmente (Größenverhältnis ≈ 8–10×), Merge nur benachbarter Stufen, höchstens 4 Stufen, atomar getauschte Leser-Sicht; bi-temporale Spalten und `source_doc_id` in jedem Segment; Tombstones bleiben bis zur untersten Stufe (INV-DELETION-1).
- **Speicherabschätzung** [P]: ≈ 16 B je Kante (Ziel 4 B, Gewicht 4 B, Zeit/Meta ≈ 8 B) + ≈ 24 B je Knoten; 1 Mio. Kanten ≈ 16 MiB plus Knoten.

### 7.3 Extraktion von Entitäten und Relationen [E]/[Z]

Für Edge-/Offline-Betrieb gilt ein **regelbasierter, deterministischer Extraktor** (kein Sprachmodell nötig), hinter demselben Trait wie ein optionaler modellbasierter Extraktor.

Regelquellen (in dieser Reihenfolge):
1. **Strukturierte Beobachtungen** der Steuerebene: `Observation.entities`, `place_id`, `source_kind = Action/Outcome` → direkte Kanten/Hyperkanten (z. B. Aktion + Objekt + Ort + Zeit → `PLATZIERT`).
2. **Etiketten und Muster:** normalisierte `labels` (Objektklassen, Personenkennungen) → Entitäten; Nähe in derselben Beobachtung → `CO_OCCURS`-Kante.
3. **Textmuster** (Regeln, z. B. „X liegt in/auf Y“) → `LOCATED_IN`.

Jede abgeleitete Kante trägt `source_doc_id`. **Automatische Extraktion ist abschaltbar** (`auto-extraction-opt-out`); im Profil `Regulated` ist sie standardmäßig **aus**, bis der Betreiber sie bewusst aktiviert (Datenschutz: abgeleitete Personenbeziehungen sind personenbezogene Daten).

Beispiel-Relationstypen [E]: `LOCATED_IN`, `PLACED`, `USED_FOR`, `CAUSED_BY`, `PRECEDES`, `PART_OF`, `OWNED_BY`, `CO_OCCURS`, `CONTRADICTS`, `SUPERSEDES`.

### 7.4 Traversierungsstrategien

| Strategie | Zweck | Parameter |
|---|---|---|
| `Hops{max_hops}` (BFS) | Einfache Nachbarschaft | Standard `max_hops = 3`; Score `0,7^hop`; `MAX_VISITED_NODES = 10.000` [V] |
| `PersonalizedPageRank` | Relevanz um Startknoten | Dämpfung 0,85, `max_iterations 100`, `epsilon 1e-6` [V] |
| `PathRag` | Verbindungspfade zwischen Konzepten | bidirektionaler Dijkstra, `max_hops 4`, Sufficiency-Gate 0,1 [W] |
| k-Pfad-Diffusion | PathRAG mit hartem Knotenbudget | budgetiert [W] |
| `TL-HFD` | Lokaler Hyperfluss auf Hypergraphen | Schattenmodus [W] |
| `APPRH` | Mittelwert-PageRank für Hypergraphen | Schattenmodus [W] |

Die Auswahl `PprAlgorithm ∈ {Auto, DensePowerIteration, ForwardPush, ShadowMode, TlHfd, ShadowModeTlHfd}` ist konfigurierbar. **`Auto` MUSS nach einem Kostenmodell wählen** (nicht pauschal nach Seed-Zahl ≤ 100):
```
Kosten(ForwardPush) ≈ c1 · 1 / (ε · α)             (unabhängig von der Graphgröße)
Kosten(Power)       ≈ c2 · Iterationen · |E|
→ wähle das Billigere; Schwellenwert über ShadowMode am realen Graph kalibriert
```

### 7.5 Personalized PageRank und Forward-Push [V]

**Idee.** PageRank fragt: „Wenn ich an meinen Startknoten loslaufe und zufällig Kanten folge (mit Wahrscheinlichkeit α springe ich zurück zum Start), wo lande ich am häufigsten?“

```
p = α · s + (1 − α) · p · W                 s = Startverteilung auf den Anker-Entitäten,
                                            W = zeilennormierte Übergangsmatrix, α = 1 − 0,85 = 0,15
```
- **Power-Iteration** rechnet über den ganzen Graphen: Kosten ≈ Iterationen · |E|.
- **Forward-Push (Andersen–Chung–Lang)** arbeitet **lokal**: Es führt zwei Größen je Knoten — Schätzwert `p(u)` und Restmasse `r(u)`.
```
initial: r(s) = 1 für jeden Startknoten (aufgeteilt), p = 0
solange es einen Knoten u gibt mit  r(u) / deg(u) > ε:
     p(u) += α · r(u)
     für jeden Nachbarn v von u:  r(v) += (1 − α) · r(u) · w(u,v) / Σw(u,·)
     r(u) = 0
```
Laufzeit ≈ O(1 / (ε · α)), **unabhängig von der Graphgröße.** Für große Graphen und kurze Latenz ist das entscheidend.
- **Hyperkanten-Expansion:** Eine Hyperkante wird als Zwischenknoten behandelt; die Masse wird auf die Teilnehmer verteilt, mit `hyperedge_decay_factor` abgeschwächt, damit große Hyperkanten die Gewichte nicht verzerren.
- Determinismus: feste Knotenreihenfolge, Seeds aus dem `Rng`-Port.

### 7.6 Ankerauswahl

Das Graph-Signal braucht Startknoten. Reihenfolge:
1. `anchor_entities` aus der Anfrage (explizit).
2. Implizit: Entitäten der Top-Text-/Vektortreffer (nach `source_doc_id` verbunden).
3. Fehlt beides → Signal leer **mit Warnung** (Kap. 6.3).

### 7.7 PathRAG und budgetierte k-Pfad-Diffusion [W]

**Idee.** Statt lose Fakten zu sammeln, sucht PathRAG **konkrete Verbindungspfade** zwischen den relevanten Knoten und gibt dem Sprachmodell die Pfade als **geordnete Ketten** — mit weniger Redundanz.

```
Beispiel: Frage „Warum ist die Werkstattlampe aus?“
Pfad:  lampe_werkstatt —[VERSORGT_VON]→ sicherung_3 —[TEIL_VON]→ stromkreis_werkstatt
        —[WURDE_GEWECHSELT]→ ereignis_gestern_16h
```

**Ablauf:**
1. Knotenpaare aus den Ankern bilden.
2. **Bidirektionaler Dijkstra** zwischen jedem Paar; Kantenkosten `c(e) = −ln(w_e)` (stärkere Kante = billiger), `max_hops = 4`.
3. **Flussbasiertes Prunen** [P]: Ressource 1,0 startet am Anker, wird an jedem Knoten auf Nachbarn aufgeteilt und je Hop mit `decay = 0,8` abgeschwächt; Pfade unter `θ_prune = 0,05` verwerfen.
4. **Pfadzuverlässigkeit** = mittlerer Ressourcenwert der Kanten des Pfads. Die Top-Pfade werden nach **aufsteigender** Zuverlässigkeit ausgegeben (verlässlichster zuletzt, nah an der Antwort).
5. **Sufficiency-Gate 0,1:** Liefert kein Pfad mindestens Zuverlässigkeit 0,1, gilt das Signal als leer (Meldung, kein Raten).
6. **Budget der k-Pfad-Diffusion:** harte Obergrenze besuchter Knoten (`MAX_VISITED_NODES`), damit zentrale Sammelknoten („Küche“, „Strom“) keine Speicherexplosion verursachen.

**Pflichtanforderung [Z]:** `PathRag` MUSS **snapshot-fähig** sein (liest denselben `CommitSeq` wie die anderen Signale). Bis dahin gilt `snapshot_unsupported_for_signal` und der Ausschluss aus der Hybridsuche.

### 7.8 TL-HFD — Thresholded Local Hyper-Flow Diffusion [W]

**Warum.** Auf Hypergraphen sind normale Graph-Algorithmen ungenau, weil eine große Gruppenkante die Gewichte verzerrt. TL-HFD behandelt Relevanz als **lokales Flussproblem** auf dem Hypergraphen und liefert einen kleinen, zusammenhängenden Bereich um die Startknoten.

**Spezifiziertes Verhalten:**
- Jeder Startknoten erhält Quellmasse; jeder Knoten hat eine **Senkenkapazität** (Masse, die er „absorbieren“ kann, grad-abhängig).
- Überschüssige Masse fließt über Hyperkanten. Für eine Hyperkante `e` mit Teilnehmerpotenzialen `x_v` verteilt sie Fluss **vom höchsten zum niedrigsten Potenzial**. Die Kosten einer Hyperkante sind eine **submodulare Schnittfunktion**; ihre **Lovász-Erweiterung** (stückweise lineare Fortsetzung auf reelle Potenziale) liefert Subgradienten, indem die Teilnehmer nach Potenzial sortiert werden.
- **Thresholded:** Nur Knoten mit Restmasse/Potenzial über einer Schwelle bleiben in der **aktiven Region**; die Berechnung bleibt lokal (Kosten abhängig von der Größe der Region, nicht des Graphen).
- Abbruch bei Restüberschuss < `delta` oder `max_iterations`.

| Parameter | Bedeutung (verbindlich) | Startwert [P] |
|---|---|---|
| `sigma` | Aktivierungsschwelle für die aktive Region | 1e-4 |
| `delta` | Abbruchtoleranz des Restüberschusses | 1e-6 |
| `gamma` | Dämpfung/Schrittweite der Potenzialaktualisierung | 0,5 |
| `max_iterations` | Obergrenze Iterationen | 100 |
| `max_top_k_expansion` | Obergrenze neu aufgenommener Knoten je Runde | 1.000 |
| `max_hyperedge_sort_size` | Obergrenze der Teilnehmer, die je Hyperkante sortiert werden (Lovász) | 64 |

Die Startwerte sind Annahmen und müssen nach Wiederherstellung am realen Graphen kalibriert werden. Die Bedeutung der Parameter ist dagegen **Teil der Spezifikation**.

**Freigabe-Gates (beide MÜSSEN erfüllt sein):**
1. **Sicherheitsgate:** ≥ 10.000 Schatten-Samples **und** mittlere Top-k-Jaccard-Übereinstimmung mit Forward-Push-PPR ≥ 0,85 (keine Regression).
2. **Wertgate:** Auf Mehr-Entitäten-Anfragen nDCG@10-Gewinn ≥ +0,02 gepaart gegenüber PPR. Ohne Wertgate bleibt TL-HFD im Schattenmodus.

### 7.9 APPRH — Averaging-based Personalized PageRank for Hypergraphs [W]

Ein mittelwertbasierter PageRank, bei dem jede Hyperkante als **Mittelungsknoten** wirkt: Masse eines Teilnehmers fließt in die Hyperkante, wird gemittelt und gleichmäßig an die Teilnehmer verteilt (abgeschwächt mit `hyperedge_decay_factor`). Er ist günstiger als TL-HFD und dient als Zwischenstufe.
- Parameter: `ppr` (PPR-Parameter), `hyperedge_decay_factor`, `max_iterations`.
- **Gate:** Produktivstellung erst nach **10 aufeinanderfolgenden bestandenen Gate-Durchläufen im Fenster von 20** (`ApprhGateMonitor`, Hysterese; Rückstufung möglich).

### 7.10 Leiden-Communities [W]

Sortiert das Wissensnetz in **Themeninseln** (z. B. „Küche“, „Werkstatt B“, „Pflegeaufgaben“). Leiden verbessert die Modularität gegenüber Label Propagation und liefert garantiert zusammenhängende Gemeinschaften.
- Parameter: `max_iterations 100`, `seed` aus dem `Rng`-Port (Beispielwert 42), konfigurierbare Auflösung, `hyperedges_included` (ob Hyperkanten zählen).
- **Auslöser:** automatisch ab 100 Graphänderungen seit dem letzten Lauf; läuft nur in der Reflexionsebene.
- **Nutzung:** Community-Boost in der Suche (Faktor 1,2 bei `same_community_as`); Grundlage für Überblicksfragen („Was geschah diese Woche in der Werkstatt?“) — mit optionaler lokaler Zusammenfassung je Community (Kap. 8.4, Gate).

### 7.11 Kanten-Verstärkung (Edge-Reinforcement) [W]

Wie Ameisenpfade: häufig gemeinsam genutzte oder auf erfolgreichen Pfaden liegende Kanten werden stärker, ungenutzte verdunsten.
```
Hebbsche Verstärkung (Ko-Okkurrenz):   hebb(e)  += η_h · cooccurrence_count
Pheromon (Erfolg):                     pher(e)  += η_p · [Traversierung auf erfolgreichem Pfad]
Verdunstung je Tick:                   hebb ← hebb · (1 − ρ),  pher ← pher · (1 − ρ)
Synaptischer Score:                    synaptic_score = α_s · hebb + (1 − α_s) · pher      (α_s Startwert 0,5)
Kantengewicht:                         w_e = clamp( w_basis + synaptic_score, 0, w_max )
```
Startwerte [P]: `η_h = 0,05`, `η_p = 0,10`, `ρ = 0,01` je Wartungstick, `w_max = 1,0`. Der `EdgeReinforcementBuffer` sammelt `push_cooccurrence`/`push_traversal` und schreibt per `flush_to_graph` im nächsten Wartungsdurchlauf. **Obergrenzen sind Pflicht**, damit ein Dauerbetrieb keine Gewichte aufbläht.

### 7.12 Perkolations-Gesundheit [W]

**Idee.** Löscht oder vergisst der Roboter Erinnerungen, kann der Graph in unverbundene Stücke zerfallen; Suche über Verbindungen funktioniert dann nicht mehr.
```
φ(t) = 2 · E_aktiv / N_aktiv            (mittlerer Grad des aktiven Graphen, nach Tombstone-Abzug)
```
Aus der Graphentheorie: Ab einem mittleren Grad von etwa 1 entsteht in Zufallsgraphen eine zusammenhängende Riesenkomponente.
- `PercolationConfig{critical_threshold, rebonding_similarity, max_new_edges_per_pass}`; Startwerte [P] `critical_threshold = 1,5` (Sicherheitsabstand über 1), `rebonding_similarity = 0,80`, `max_new_edges_per_pass = 100`.
- Fällt `φ` unter `critical_threshold`, läuft ein **Re-Bonding-Durchlauf**: Kandidatenpaare aus bisher nicht verbundenen Entitäten, deren Embedding-Ähnlichkeit ≥ `rebonding_similarity`, werden als **Vorschlags**kanten (`proposed`, niedriges Gewicht, mit Herkunft „percolation“) angelegt — höchstens `max_new_edges_per_pass`.
- Feature `graph-connectivity-health` (Alias `physio-percolation`), Default aus.

### 7.13 Widerspruchsregister und Hyperkanten-Vorschläge [S]/[W]

- Der `ConsistencyEnforcer` **liefert Kandidaten, löscht aber nie selbst.** Er erzeugt `CONTRADICTS`-Kanten; erst ab **3 Widersprüchen** gegen dieselbe Aussage wird sie unterdrückt (suppress, nicht gelöscht).
- Hyperkanten-Vorschläge entstehen aus wiederkehrenden Ko-Okkurrenzen und werden als `proposed` markiert; ein Mensch oder die Konsolidierung (Kap. 8.4) bestätigt.
- Weltveränderung (Stuhl verschoben): Die alte Aussage erhält `business_valid_to = jetzt`, die neue öffnet ein neues Fenster (bi-temporal), statt zu überschreiben.

### 7.14 Löschkaskade und Lokalität (P-24) [V]/[W]

Löschkosten sind proportional zur **lokalen Nachbarschaft**, nicht zur Graphgröße.
- Wird `source_doc_id` gelöscht, werden alle davon abgeleiteten Kanten/Hyperkanten per Provenienz-Index entfernt.
- Hyperkanten-Kaskade: **synchron bis 1.000 betroffene Hyperkanten**, der Rest über `DeferredHyperedgeQueue` (≤ 1.000 je Tick), persistent, absturzsicher; Reihenfolge der Lock-Erwerbung kanonisch sortiert.
- **INV-DELETION-2:** Nach `remove_with_graph_repair` zeigt kein Zeiger mehr auf die gelöschte ID.

### 7.15 Schattenmodus (gemeinsames Verfahren)

Jede Variante (TL-HFD, APPRH, neue Fusion, Bandit-Policy) läuft zunächst **parallel zum Baseline-Algorithmus**, ohne Einfluss auf das Ergebnis. Eine `ShadowSink` protokolliert je Anfrage: Baseline-Ergebnis, Kandidat, MAE der Scores, Top-k-Überlappung/Jaccard, Latenz beider. Ein `FlipGate` entscheidet über die Beförderung (Hysterese, Rückstufung). Protokolliert wird **ohne Personendaten** (nur Kennungen und Zahlen).

---

## 8. Gedächtnis-Lebenszyklus und Kognition (`contextra-cognition`)

### 8.1 Lebenszyklus

```
Wahrnehmung ──► Working ──► Episodic ──(Schlafzyklus)──► Semantic / Procedural
                    │            │                              │
                    └─ Scratch   └─ Decay (verblassen) ─► Vergessen (Kandidat) ─► delete ─► erase
```
Drei Stufen des „Weggehens“ — bewusst getrennt:
| Stufe | Wirkung | Umkehrbar |
|---|---|---|
| **Verblassen** (Decay) | Rang in der Suche sinkt; Eintrag bleibt | ja (Rehearsal) |
| **Retire/`delete`** | Ab `CommitSeq` logisch unsichtbar; Bytes bleiben | bis `erase` |
| **`erase`** | Physisch aus allen aktiven Dateien entfernt, mit Nachweis | nein |

### 8.2 Adaptiver Zerfall (`AdaptiveDecayController`) [W]

Die Halbwertszeit hängt von **Wichtigkeit und Nutzung** ab: Wichtiges und oft Genutztes überlebt länger.
```
s_i   = clamp( 0,5 · importance_i + 0,5 · access_score_i , 0, 1 )
        access_score_i = ln(1 + access_count_i) / ln(1 + A_ref)            (A_ref Startwert 50)
h_i   = base_half_life_tx · ( 1 + κ · s_i )                                (κ = 2,0, base = 10.000)
factor_i = 0,5 ^ ( elapsed_i / h_i )
```
- **Zwei Schwellen:** `factor < 0,05` (`DECAY_DELETION_THRESHOLD`) → Kandidat für Retire/Verdichtung; `factor < 0,01` (`eviction_threshold`) → physisch löschbar nach erfolgreicher Verdichtung.
- **Ausnahmen:** `pinned = true` (INV-ROB-7), `trust = HumanProvided` mit `importance ≥ 0,8`, `memory_type = Semantic` (kein Zerfall).
- **Rehearsal** [E]: Wird eine Erinnerung bei einem **erfolgreichen** Abruf tatsächlich genutzt, erhöht sich `access_count`; der Zerfall bleibt transaktionsbasiert.
- Läuft ausschließlich in der Reflexionsebene, budgetiert (max. Einträge je Durchlauf, unterbrechbar).

### 8.3 Schlafzyklus: Konsolidierung [W]

**Idee.** Wie im Schlaf werden ähnliche Erlebnisse zu stabilem Wissen verdichtet, damit der Roboter nicht im eigenen Datenmüll erstickt.

**Auslöser** (alle über den `Clock`-Port, nie Wanduhr): Roboter im Leerlauf **und** am Lader oder Akku ≥ 50 %; **oder** Episodenanzahl seit letztem Lauf > `N_cons` (Startwert 5.000); **oder** Missionsende.

**Dreistufige Pipeline** (`ConsolidationPipelineResult{structural, synthesis, aggregation}`):

**Stufe 1 — Strukturelle Konsolidierung (immer verfügbar, deterministisch):**
1. Kandidatenbildung: Episoden mit Kosinusähnlichkeit ≥ `θ_cons` (Startwert **0,90**), lokal begrenzt auf die Nachbarschaft (P-24, kein globaler Paarvergleich).
2. **Transitivitäts-Veto (INV-DEDUP-TRANSITIVITY-1):** Nur weil A ≈ B und B ≈ C gilt, dürfen A und C nicht automatisch verschmelzen (Kettenbildung → Einheitsbrei). Ein Cluster wird nur akzeptiert, wenn **alle** Paare `sim ≥ θ_trans` (Startwert **0,80**) erfüllen; sonst wird er geteilt. Die Zahl der Paarprüfungen ist **budgetgekoppelt** (`max_pair_checks`).
3. Je akzeptiertem Cluster ein **extraktiver Zusammenfassungsknoten**: Schwerpunkt-Embedding, häufigste Etiketten, Zeitspanne, Anzahl `n`, Verweise auf alle Quellen.

**Stufe 2 — Generative Synthese (optional, nur Base/Regulated, Gate):** Ein lokales Sprachmodell formuliert aus dem Cluster eine kurze Aussage. **Jede** Aussage MUSS die Grounding-Prüfung (8.4) bestehen; sonst Verwerfen und Stufe-1-Ergebnis behalten.

**Stufe 3 — Aggregation (LeanRAG-artig, optional):** Wiederkehrende Muster werden zu **Super-Hyperkanten** verdichtet (`SuperEdgeDraft{cluster_pair, participants, child_edge_ids, weight}`), die auf ihre Kind-Kanten verweisen; Kanten-Tombstones und Super-Hyperkanten werden **atomar** angewendet (`CsrGraphSuperEdgeSink`).

**Nebenläufigkeit (OCC):** Jede Konsolidierung läuft als `ConsolidationSession{collection, source_docs, intent_key, target_id, base_tx}` mit **optimistischer Nebenläufigkeitskontrolle**: `start → validate_occ → execute → commit`. Hat sich eine Quelle seit `base_tx` geändert, bricht die Sitzung ab (`abort`) statt zu überschreiben. Ein `ConsolidationLockGuard` verhindert parallele Läufe; Knoten werden in **kanonischer Reihenfolge** gesperrt.

**Nach erfolgreichem Commit:** Zusammenfassung wird `Semantic` (ohne Zerfall); Quellepisoden erhalten `References`/`Supersedes`-Verknüpfung und **beschleunigten Zerfall**, werden aber erst nach bestandener Prüfung löschbar. **Provenienz bleibt erhalten** (`source_doc_ids`) — bei Löschung einer Quelle wird die Zusammenfassung neu bewertet (Kaskade, 7.14).

**Abnahme:** Wie die Kognition insgesamt (8.10).

### 8.4 Grounding-Validator (GASP) [S]/[W]

Prüft nach der Textgenerierung, ob jede Behauptung durch die abgerufenen Quellen **belegt** ist, und bremst unbelegte Aussagen.
- `GaspConfig{threshold, warmup_required = 10, max_observations = 2000, fingerprint}`.
- **Grounding-Score** je Behauptung: Maß der Stützung durch die besten Quellchunks (z. B. Ähnlichkeit/Entailment-Näherung). Der Schwellenwert wird über `record_external_feedback` (menschliche oder Aufgabenrückmeldung) nachjustiert; vor `warmup_required` Beobachtungen gilt ein **konservativer fester Schwellenwert**.
- **Pflicht [Z]:** In der Konsolidierungspipeline produktiv verdrahtet — jede konsolidierte Erinnerung wird gegen ihre Quellbelege geprüft, bevor sie episodisches Gedächtnis verdichtet.
- Ausgabe: `grounded: bool`, `score`, `unsupported_claims`.

### 8.5 Belief-Revision und Widersprüche

Siehe 7.13. Regeln bei Konflikt zwischen neuer Beobachtung `n` und vorhandener Aussage `a`:
1. Beide behalten, `CONTRADICTS`-Verknüpfung anlegen.
2. Bevorzugung nach `(trust_rank, recency, confidence)`: `HumanProvided/System > Verified > Perceived`.
3. Eine `Perceived`-Beobachtung überschreibt nie eine `Verified`/`HumanProvided`-Aussage (INV-ROB-4); sie wird als Hinweis „Welt könnte sich verändert haben“ vermerkt und löst eine Nachprüfung durch die Steuerebene aus (Daten, kein Befehl).

### 8.6 Prozedurales Gedächtnis (Fähigkeiten) [E]

Eintrag `Skill{name, precondition_text, steps_summary, last_outcome, successes, failures}`.
- **Erfolgsschätzung** als Beta-Posterior: `p ~ Beta(successes + 1, failures + 1)`; Anzeige `mean = (s+1)/(s+f+2)`.
- `StepFloor{access_count_floor = 50}`: Ein bewährter Ablauf (≥ 50 Nutzungen) verliert nie mehr als die Hälfte seines Gewichts.
- Contextra **speichert und liefert** Fähigkeitswissen; die **Ausführung** bleibt in der Steuerebene (INV-ROB-1).

### 8.7 Arbeitsgedächtnis und CLM-Scratchpad [Z]

Für lange Missionen (> 100 Schritte) wird der Arbeitskontext nicht endlos angehängt, sondern in einen **unveränderlichen** und einen **temporär editierbaren** Teil getrennt.

- **`PinnedRegion`:** Systemprompt, Gesamtziel, Sicherheitsregeln — über diese Typen **nicht editierbar**.
- **`ClmScratchpad`:** Arbeitskontext des aktuellen Teilziels, implementiert über `VolatileContextVault` (nur RAM, `mlock`-Versuch, Zeroize beim Verwerfen, `max_capacity 512 MiB`; keine neue Speicherklasse). `mem_lock` MUSS auf Plattformen ohne echte Sperre `false` melden.
- **Deterministische Trigger (`GoalCondition`):** Statt Modell-Selbstentscheidung werden Bedingungen strukturiert ausgewertet (Feldvergleich auf `StepResult::output`, Tokenschwelle, Kantenname). Bewusst konservativer als „freies Self-Editing“.
- **`checkpoint_and_reset()`:** Bei erfüllter Bedingung wird der Scratchpad geleert (`PurgeReceipt`, Zeroize), ein `ScratchpadCheckpoint` entsteht und geht an den nächsten Teilzielschritt und optional als vorverdichteter Eingabeknoten an die Konsolidierung.
- **Audit (INV-CLM-SCRATCHPAD-2):** Jede Änderung → `ContextEditAuditRecord` (hash-verkettet). Schutz gegen Selbstvergiftung durch persistierte Prompt-Injections.
- **KV-Cache-Kopplung (INV-CLM-SCRATCHPAD-1):** Ein Reset invalidiert nur den zugehörigen Zweig im Prefix-Radix-Baum; der gepinnte Basiskontext bleibt gecacht.
- **Offene Entscheidung:** Die Kopplung läuft über einen neuen Port in `contextra-ports` (sauber) **oder** eine dokumentierte Ausnahme der Ring-Trennung — schriftlich zu entscheiden vor Produktivsetzung (Kap. 17).
- **Nicht-Ziel:** Kein freies, uneingeschränktes Self-Editing durch das Modell.

### 8.8 Abgrenzung der Gedächtnisarten im Betrieb

| Frage des Roboters | Quelle |
|---|---|
| „Was tue ich gerade?“ | Working / Scratchpad |
| „Was ist gestern in Raum 3 passiert?“ | Episodic (+ zeitgefilterte Suche) |
| „Wo steht der Werkzeugschrank?“ | Semantic (+ Graph) |
| „Wie greife ich runde Objekte?“ | Procedural |
| „Warum ist X passiert?“ | Graph-Pfade (PathRAG) + Episodic |
| „Welche Regeln gelten?“ | `rules` (pinned) |

### 8.9 Messgrößen der Kognition (Pflicht-Metriken)

Verdichtungsrate (Episoden → Zusammenfassungen), Anteil vom Veto abgelehnter Cluster, Grounding-Bestehensrate, Anteil gelöschter Quellen nach Verdichtung, Rekonstruktionsfehler (Anteil von Fragen, die vor der Verdichtung beantwortbar waren und danach nicht mehr — **das Kernmaß der Verdichtungsqualität**), Dauer und Energie je Zyklus.

### 8.10 Abnahme der Kognition [Z]

Die Kognitions-Pipeline gilt erst nach Validierung gegen einen **realen, mehrstufigen Workflow mit > 500 Schritten** (oder aufgezeichnetes Replay realer Roboterlogs) als produktionsreif — nicht nach Vorliegen einzelner Module mit synthetischen Daten. Bis dahin darf sie nicht als produktionsreif beworben werden.

---

## 9. Adaptive Steuerung und Selbstüberwachung (`contextra-adapt`, `contextra-router`)

Diese Schicht macht das Gedächtnis anpassungsfähig, wenn niemand danebensteht, um Parameter nachzujustieren. Sie ist **vollständig optional**: Das System funktioniert mit festen Parametern. Jede Funktion hier unterliegt den Freigabestufen G0–G5 und der Schattenpflicht (INV-ROB-8).

### 9.1 Drei Sicherheitsnetze jeder adaptiven Funktion

1. **Harte Grenzen:** Jeder gestellte Parameter hat Minimum/Maximum (Pool 50–200, `ef` 16–256, α-Multiplikator ≤ `alpha_max_multiplier` usw.). Die Anpassung kann das System nie außerhalb dieser Grenzen führen.
2. **Schattenmodus:** Neue Policy läuft parallel, schreibt nur Protokolle (Kap. 7.15, 9.8).
3. **Rückfall:** Ein Schalter (`adaptive_enabled = false`, pro Funktion) und ein automatischer Rückfall auf feste Standardwerte bei `DriftDetected` ohne Erholung, bei nicht endlichen Zahlen oder bei Verletzung eines Gate-Kriteriums.

Der Rechenaufwand der gesamten adaptiven Schicht darf **≤ 2 % CPU-Zeit** der Gedächtnisebene betragen (Metrik, Alarm). [P]

### 9.2 PID-Regler für Latenz und Suchaufwand [W]

**Idee.** Wie der Tempomat im Auto: Wird die Suche langsamer als das Ziel, verkleinert der Regler den Kandidatenpool; läuft alles zügig, vergrößert er ihn für bessere Qualität.

```
Regelgröße (Messung):   p95-Latenz der letzten Fenster (z. B. 20 Anfragen)         y
Sollwert:               target_latency_ms (L2: 100 ms)                              r
Fehler (normiert):      e = (r − y) / r                                             (positiv = Luft nach oben)
Integral:               I ← clamp( I + e·Δt , −MAX_INTEGRAL , +MAX_INTEGRAL )       MAX_INTEGRAL = 10,0   (Anti-Windup)
Differenzial:           D = (e − e_vorher) / Δt        (auf der gefilterten Messung)
Stellgröße:             u = kp·e + ki·I + kd·D
Pool-Update:            pool ← clamp( pool + round( u · (k_max − k_min) ) , k_min , k_max )     k_min = 50, k_max = 200
```
- **Anti-Windup (INV-PID-ANTIWINDUP-1):** Der aufsummierte Fehler wird geklemmt. Ein kurzer Festplatten-Hänger (Compaction) soll den Regler **nicht** minutenlang aus dem Tritt bringen. Zusätzlich: Integration pausiert, solange die Stellgröße an einer Grenze sättigt.
- **Startwerte [P]:** `kp = 0,30`, `ki = 0,05`, `kd = 0,10`; Abtastzeit = je Anfragefenster. **Pflicht:** Kalibrierung durch Sprungantwort-Simulation (Latenzsprung ×2) vor G3.
- **Typen:** `RerankPidController{kp,ki,kd,target_p95_latency_ms,k_pool,k_min,k_max}`, `PidLatencyController` (steuert `k_pool` **und** `max_hops` der Multi-Step-Suche), `PidController` mit `AntiWindupController`-Eigenschaft.
- **Pflicht [Z]:** `pid_regulated_candidate_pool` MUSS einen produktiven Aufrufer haben; ein Mechanismus ohne Aufrufer zählt nicht als umgesetzt.
- **Gate G3:** Bei Lastsprung: Überschwingen ≤ 20 %, Einschwingzeit ≤ 10 Abtastwerte, keine Dauerschwingung; p95-Latenz ≤ Sollwert in ≥ 95 % der Fenster **und** Qualität (nDCG@10) ≥ Festpool − 0,01. Sonst bleibt ein fester Pool.

### 9.3 Homöostat: mehrere Regelgrößen [E]

Der Homöostat hält interne Größen in Sollbereichen (mit Totband gegen Flattern) und koordiniert die Einzelregler:

| Größe | Sollbereich [P] | Stellglied |
|---|---|---|
| Such-p95-Latenz | ≤ Klassenbudget | Rerank-Pool, `max_hops`, `ef` |
| RAM-Auslastung | ≤ 80 % `max_ram_mb` | Cache-Größe, Reflexion pausieren, Eviction |
| Schreibverstärkung | ≤ 8 | Compaction-Drosselung |
| Gerätetemperatur | ≤ Herstellergrenze − Marge | Hintergrundarbeit drosseln |
| Akkustand | ≥ `battery_low` | Reflexion/Compaction stoppen |
| WAL-Queue-Tiefe | < 100 | Backpressure-Level |

### 9.4 Modellwahl-Routing (kontextabhängige Bandits) [W]

Das Gedächtnis fragt manchmal ein lokales Sprachmodell (Zusammenfassung, Umformulierung, Antwort). Der Router wählt zwischen **Armen** (Optionen), z. B.:

| Arm | Beschreibung |
|---|---|
| `retrieval_only` | Nur Trefferliste, kein Modell (billig, schnell) |
| `slm_small` | Kleines stromsparendes Modell |
| `slm_large` | Größeres Modell |
| `ask_human` | Nachfrage an die Steuerebene/den Menschen |

`RoutingStrategy ∈ {Cascade, ContextualBandit, FlowCorrectedThompson}`. **`Cascade`** (feste Regeln: erst klein, bei geringer Konfidenz größer) ist die **Baseline**; Bandits müssen sie schlagen.

**Kontextmerkmale `x`** (Dimension d ≈ 8–16) [E]: Anfragelänge, kalibrierte Retrieval-Konfidenz, Abstand Top-1/Top-2, Anzahl Entitäten, Anzahl Runden, Akkustand, Temperatur, Missionspriorität, Latenzbudget, Tageszeit-Klasse.

**Belohnung** [E]: `reward = quality − λ_e · energy_norm − λ_t · latency_overrun`, mit `quality ∈ [0,1]` aus Aufgabenerfolg, Nutzerrückmeldung oder Grounding-Prüfung; `λ_e = 0,2`, `λ_t = 0,3` [P]. Ohne verlässliches Qualitätssignal bleibt der Router bei `Cascade`.

### 9.5 LinUCB (Linear Upper Confidence Bound) [W]

**Idee.** Für jeden Arm wird per Regression geschätzt, wie gut er in der aktuellen Situation `x` ist, plus ein **Unsicherheitsbonus**. Gewählt wird der Arm mit dem besten optimistischen Wert — so probiert das System Unbekanntes aus, bleibt aber bei Bewährtem.

```
je Arm a:   A_a = λ·I + Σ x xᵀ        b_a = Σ r · x         θ_a = A_a⁻¹ · b_a
Score:      s_a(x) = xᵀ θ_a  +  α · sqrt( xᵀ A_a⁻¹ x )
Wahl:       a* = argmax_a  s_a(x)
Update:     A_a ← A_a + x xᵀ,   b_a ← b_a + r x
```
**Sherman–Morrison** aktualisiert die Inverse in O(d²) statt O(d³):
```
A⁻¹ ← A⁻¹ − ( A⁻¹ x xᵀ A⁻¹ ) / ( 1 + xᵀ A⁻¹ x )
```
**Zahlenbeispiel.** Arm A: Schätzwert 0,60, Unsicherheit 0,05 → Score 0,65. Arm B: Schätzwert 0,50, Unsicherheit 0,30 → Score 0,80. Gewählt wird B, weil B noch zu wenig erprobt ist. Nach genügend Erfahrung schrumpft der Bonus, und die Wahl folgt dem Schätzwert.

**Varianten (`BanditImplementation`):**
| Variante | Speicher/Zeit je Update | Einsatz |
|---|---|---|
| `ShermanMorrison` | O(d²) | Standard bei d ≤ 32 |
| `DiagonalApproximation` | O(d) | Micro-Profile |
| `SketchedProjection` | O(k·d), `R ∈ ℝ^{k×d}` (Seed aus `Rng`) | große d |
| `FlowCorrectedThompson` | siehe 9.6 | Drift-robust |

`BanditProfileState{theta, sigma_sq, inv_a, work_buf, alpha, alpha_base, alpha_max_multiplier, lambda, mu, gamma, …}`. Startwerte [P]: `λ = 1,0`, `α_base = 1,0`, `alpha_max_multiplier = 3,0`, Diskontierung `γ = 0,999`.
- **Numerik:** Nach jedem Update Symmetrie erzwingen, auf endliche Werte prüfen; bei nicht endlichen Zahlen **Reset** des Arms auf `cold_start` und Zählung.
- **Kaltstart:** Bis ein Arm ≥ `n_min` (Startwert 20) Beobachtungen hat, gilt die Cascade-Regel.
- **Reproduzierbarkeit:** Kein verstecktes Zufallselement (LinUCB ist deterministisch); Gleichstand → kleinster Arm-Index.

### 9.6 Flow-Corrected Thompson Sampling (FC-TS) [W]

**Idee Thompson.** Statt fester Obergrenze wird je Arm eine **Zufallsstichprobe** aus der geschätzten Erfolgsverteilung gezogen; der Gewinner wird gewählt. Beispiel: Arm A mit 8 Erfolgen/2 Fehlschlägen → Beta(9,3), Arm B mit 1/1 → Beta(2,2). B hat eine breite Verteilung und gewinnt gelegentlich — solange er unsicher ist.

**Kontextuelle Form (Bayessche lineare Regression):**
```
Posterior je Arm:   θ ~ N( μ , σ² · A⁻¹ )                    (σ² = noise_var)
Ziehung:            θ̃ = μ + explore_scale · σ · L · z         (A⁻¹ = L Lᵀ, z ~ N(0, I)) , z aus FcTsRng::next_standard_normal
Wahl:               a* = argmax_a  xᵀ θ̃_a
```
**„Flow-Correction“ (Drift-Korrektur).** Langlebige Systeme verändern sich: Was im Januar gut funktionierte, kann im Juli veraltet sein. FC-TS schätzt aus einem gleitenden Fenster (`window_capacity`) eine **Drift-Rate** des Parametervektors und verschiebt den Mittelwert je Schritt entsprechend:
```
drift_rate ← Regression der μ-Verläufe im Fenster (ridge: drift_ridge)
μ ← μ + drift_rate,   ‖drift_rate‖ ≤ max_drift_norm
```
`FcTsConfig{dim, lambda, noise_var, window_capacity, explore_scale, drift_ridge, max_drift_norm}` (mit `validate()`; Fehler `DimensionMismatch`, `NonFinite`, `InvalidConfig`). Startwerte [P]: `lambda 1,0`, `noise_var 0,25`, `window_capacity 200`, `explore_scale 1,0`, `drift_ridge 1,0`, `max_drift_norm 0,05`.
Der Name „Flow-Corrected“ ist die Bezeichnung dieses Projekts für diese driftangepasste Variante; die Verhaltensdefinition steht oben.
- **Determinismus:** Ziehung nur über den Trait `FcTsRng` (`next_u64`, `next_f32`, `next_standard_normal`), Seed aus `Rng`-Port, mit protokollierter Sequenznummer.

### 9.7 RIE-Greedy (Regularization-Induced Exploration) und Personalisierung [W]

Erzeugt Exploration **ohne Zufall**: Ein rein gieriger Wahlmechanismus auf einem **regularisierten** Schätzer (`precision_inv`, `info_vector`, `lambda`, `gamma`); die Regularisierung führt zu natürlicher Vorsicht bei wenig Daten. `RieGreedyProfile::{mu_hat, predict, update, trace_precision_inv}`. Einsatz: **Personalisierung pro Nutzer/Raum** (z. B. welche Antwortlänge oder Detailtiefe diese Person bevorzugt) mit sehr wenigen Beobachtungen. Das Profil gehört zum jeweiligen Mandanten/Nutzer und wird beim Löschen dieses Nutzers **mit gelöscht**.

### 9.8 Off-Policy-Auswertung (IPS) [W]

**Zweck.** Eine neue Routing-Strategie `π'` offline anhand alter Protokolle bewerten, ohne sie am laufenden Roboter zu riskieren.
```
V̂(π') = (1/n) · Σ_i  r_i · min( π'(a_i | x_i) / π₀(a_i | x_i) , M )          M = 10 (Gewichtsklemmung) [P]
selbstnormiert:  V̂_SN = Σ r_i·w_i / Σ w_i
```
Voraussetzung: Die Protokollierung speichert `(x, a, r, π₀(a|x))` (Propensity). Einträge mit Propensity 0 oder nicht endlichen Werten werden **verworfen und gezählt** (`discarded`). `OffPolicyEvaluator::{observe, estimate, cumulative_ips, samples, discarded, stats}`.
**Gate für Schatten→Produktion:** `n ≥ 1.000` Entscheidungen, untere Grenze des 95-%-Konfidenzintervalls von `V̂(π') − V̂(π₀)` > 0 (Bootstrap).

### 9.9 Drift-Erkennung (Lyapunov, Catoni, Ensemble) [W]

**Frage:** Hat sich die Welt (oder der Roboter) so verändert, dass die gelernten Annahmen nicht mehr stimmen? Beispiele: Umbau der Werkstatt, neue Beleuchtung, Verschleiß, Modellupdate, neuer Nutzer.

**Lyapunov-Drift-Wächter.** Über ein Fenster werden diskrete Divergenzen `d_t = KL( P_baseline ‖ P_t )` zwischen der Basis-Scoreverteilung und der aktuellen berechnet. Der **diskrete Lyapunov-Exponent**
```
λ_L = (1/(n−1)) · Σ ln( d_{t+1} / d_t )        über divergence_history
```
misst, ob die Abweichungen **exponentiell auseinanderlaufen** (Instabilität). `λ_L > threshold` über mehrere Fenster → `DriftDetected`. Zu wenig Daten → `InsufficientData`. `LyapunovResult ∈ {Stable, DriftDetected, InsufficientData}`.

**Catoni-Detektor.** Ein **ausreißerrobuster Mittelwertschätzer** (Catoni-M-Schätzer mit Einflussfunktion `ψ(x) = sign(x)·ln(1 + |x| + x²/2)`), kombiniert mit einer **CUSUM-Statistik**, schlägt nicht bei einem einzelnen Messfehler Alarm:
```
μ_C,t = Catoni-Schätzung der Belohnung im Fenster
S_t   = max(0, S_{t−1} + (baseline − μ_C,t) − slack)
Alarm, wenn S_t > threshold
```
**Ensemble (`EnsembleDriftWatcher`):** Beide Wächter laufen parallel; Alarm bei **Übereinstimmung beider** oder bei einem Wächter über mehrere aufeinanderfolgende Fenster (konfigurierbar; Standard: Übereinstimmung).

**Reaktion (`DriftPolicyBridge{watcher, k_drift, alpha_max, gamma}`):** Bei Drift wird die Explorationsstärke temporär erhöht: `α ← min(α · (1 + k_drift), α_max)`, ältere Beobachtungen werden mit `γ` abgewertet; danach klingt `α` auf `α_base` ab. Zusätzlich: Kalibrierung neu starten (6.5) und Baseline neu setzen (`set_baseline`), Ereignis an die Steuerebene melden. **Die Steuerebene entscheidet, ob sie darauf reagiert** (INV-ROB-1).

### 9.10 Cloud-Egress-Guard im Routing [W]

Ein Arm mit externem Dienst existiert nur im Profil, das ihn ausdrücklich erlaubt. Selbst dann gilt Kap. 11.6 (Egress-Gateway, fail-closed). Im Roboterstandard gibt es **keinen** Cloud-Arm.

### 9.11 Beobachtbarkeit und Erklärbarkeit der Adaptivität

Jede adaptive Entscheidung wird protokolliert: gewählter Arm, alle Scores, Propensity, Kontextvektor-Hash (ohne Personendaten), Drift-Status, Parameterstände. Die Frage „Warum hat das Gedächtnis so reagiert?“ MUSS aus dem Protokoll beantwortbar sein. Zustände (Matrizen, Fenster) werden versioniert im Store abgelegt, mit Reset-Funktion und Formatversion.

### 9.12 Evidenzlage und Konsequenz (verbindlich für Produkttexte)

Online-Bandits, PID-Latenzregler und Drift-Wächter haben im Gedächtnisbetrieb **keine veröffentlichte Evidenz für diesen Einsatz**; sie sind etablierte Methoden anderer Gebiete (Regelungstechnik, Online-Lernen). Contextra behauptet daher nicht, dass sie hier helfen, sondern **fordert den Nachweis** (G3) gegen die einfache Alternative (fester Pool, `Cascade`-Regeln, feste Schwellen) auf realen Roboterdaten.

---

## 10. KV-Cache und lokale Inferenz (`contextra-kvcache`, `contextra-infer-*`)

### 10.1 Zweck

Lokale Sprachmodelle berechnen bei jedem Prompt den gesamten Kontext (Prefill) teuer neu. Der **KV-Cache** (Key/Value-Tensoren der Aufmerksamkeit) kann für gemeinsame Prompt-Anfänge (Systemregeln, Roboterregeln, wiederkehrender Missionskontext) wiederverwendet werden. Das spart Zeit und Energie. Die Funktion ist **optional** und nur relevant, wenn das System ein eigenes Inferenz-Backend mit KV-Zugriff nutzt (z. B. GGUF über Candle); bei reinen HTTP-Diensten wirkt der Server-Cache des Dienstes.

### 10.2 Prefix-Radix-Baum [W]

- Tokenfolgen werden in einem **Radixbaum** nach Präfix abgelegt; ein neuer Prompt findet den längsten gemeinsamen Präfix und berechnet nur den Rest.
- `KvReusePolicy ∈ {Always, CostBased{min_prefix_len: 4} (Standard), Never}`. `CostBased` verwendet den Cache nur, wenn der Präfix mindestens `min_prefix_len` Blöcke lang ist (sonst überwiegt der Verwaltungsaufwand).
- **Budgets je Mandant:** 256 MiB gesamt, davon gepinnt höchstens 64 MiB; 32 Shards; höchstens 256 Segmente je Mandant. Auf Micro-Profilen deutlich kleiner (Profilwert).
- **Content-Addressed Store:** Segmente werden über den Inhaltshash adressiert (Deduplikation).
- **Mandantenisolierung:** Jeder Mandanten-Präfix ist strukturell getrennt; kein Zugriff auf fremde gecachte Segmente (VETO-F10).
- **Stabilität des Präfixes:** Damit der Cache trifft, MUSS der Kontext-Packer (6.10.3) den stabilen Teil zuerst und **ohne anfragespezifischen Zufall** ausgeben.

### 10.3 KIVI-Quantisierung (2 Bit) [W]

Der KV-Cache wächst mit der Kontextlänge und frisst RAM. KIVI quantisiert ihn auf 2 Bit:
- **Keys** werden **kanalweise** quantisiert (Gruppen von `key_group_size = 16` Kanälen), **Values** **tokenweise**, asymmetrisch mit `scale` und `zero_point` je Gruppe (`KiviBlockMeta{bits_per_value, scale, zero_point, original_len, num_tokens, num_channels, key_group_size, quantize_values, key_scales, key_zero_points, …}`).
- Die jüngsten Tokens bleiben in voller Genauigkeit (Residualfenster), ältere werden komprimiert.
- **Gate G3:** Aktivierung erst, wenn für das **konkrete Zielmodell** gemessen ist: Antwortqualität auf dem Roboter-Prüfkorpus sinkt um ≤ 1 Prozentpunkt bei ≥ 3× KV-Speicherersparnis. Literaturwerte genügen nicht.

### 10.4 Aufmerksamkeitsbasierte Verdrängung [W]

Ist der Cache voll, werden zuerst die Tokens verdrängt, auf die das Modell kaum geachtet hat:
```
Verdrängungspriorität(token) = kumulierte Aufmerksamkeit (niedrig = zuerst raus)
geschützt: die ersten n_sink Tokens (Startsenke, Startwert 4) und das letzte Fenster W (Startwert 256)
```
Implementierung im `eviction_worker` (Hintergrund). Verdrängung darf die Ergebnisse **nicht nichtdeterministisch** machen: Die Verdrängungsreihenfolge ist durch Aufmerksamkeitswerte und feste Tie-Breaks bestimmt.

### 10.5 Löschung im KV-Cache (Crypto-Shredding) [W]

Cache-Segmente der Tier-2-Ebene (Platte) sind **verschlüsselt**. Löschen = **Schlüsselvernichtung** (Crypto-Shredding): Ist kein Klartextschlüssel mehr rekonstruierbar, gilt das Segment als vollständig gelöscht. Im Profil mit Löschnachweis ist `KvDeleteMode = CryptoShred` Pflicht (INV-KV-DELETE-1). Ein PII-Treffer erzwingt `CryptoShred` statt `TombstoneOnly` (Kap. 11.6).

### 10.6 Backends und Modellbindung

| Backend | Zweck | Grenzen |
|---|---|---|
| HTTP (Ollama, OpenAI-kompatibel) | Embeddings, Generierung | Timeout 30 s, Connect 5 s, `MAX_RETRIES = 3` bei vorübergehenden Fehlern; **nur lokaler Host im Roboterstandard** |
| Candle (GGUF) | Lokale Inferenz im Prozess, KV-Zugriff | Optionales Feature; nur Base/Regulated |
| ONNX | Cross-Encoder/Embeddings | Optional; Lizenz der Modelle prüfen (z. B. nichtkommerzielle Lizenzen) |

**Modellbindung:** Jede Collection speichert den **Fingerabdruck** des Embedding-Modells (Name, Version, Dimension, Normalisierung). Wechselt das Modell, ist ein **Re-Embedding** nötig: neue `GenerationId`, Hintergrundneuberechnung, Doppelleser (alte Generation bleibt lesbar), atomarer Wechsel; bis dahin lehnt ein Mismatch Schreib-/Suchzugriffe mit `ModelMismatch` ab (kein stilles Mischen von Vektorräumen).

### 10.7 Energie und Inferenz-Budget [E]

Jeder Modellaufruf trägt ein Budget (`max_tokens`, `max_ms`, `max_joules` falls messbar). Der Router (9.4) berücksichtigt Akku und Temperatur. Bei Überschreitung: Abbruch und `degraded`-Antwort.

---

## 11. Sicherheit, Datenschutz, Nachvollziehbarkeit

### 11.1 Verschlüsselung und Schlüssel [V]

| Baustein | Eigenschaft |
|---|---|
| Datenverschlüsselung | AES-256-GCM-SIV (nonce-missbrauchsresistent), HKDF-Unterschlüssel je Datenklasse (`BlobClass`) |
| Schlüsselhierarchie | Argon2id-abgeleiteter KEK umhüllt das Store-DEK (`keys.hdr`, Magic `CKH1`); **ein** DEK je Store |
| Schlüsselquelle (`KeySource`) | Austauschbar: Passwort, Schlüsseldatei, **Hardware-Schlüsselspeicher** (TPM/Secure Element/Keystore des SoC) [E] |
| WAL-Integrität | CRC-32 je Frame; optional HMAC-Kette (Profil `Full`); Legacy-Schlüsselfallback nur explizit, geloggt (INV-WAL-LEGACY-KEY-1) |
| Schlüsselhygiene | Schlüsseltypen ohne `Clone`/`Default`/`Serialize`; `VolatileEncryptionKey` mit `emergency_wipe`, geschwärztes `Debug`, Zeroize-on-Drop |
| Audit-Kette | `AuditChain` (HMAC-verkettet) mit Ed25519-signiertem Kettenkopf (Nicht-Abstreitbarkeit); `RevocationLog` (Schlüsselwiderrufe, fail-closed bei Manipulation) |
| Commitments | `compute_record_commitment` + verschlüsseltes Salt: Audit-Einträge können vertrauliche Attribute referenzieren, ohne sie im Klartext zu enthalten |

**Roboter-Anforderung [E]:** Der Schlüssel MUSS **nicht** im Klartext auf demselben Datenträger liegen wie die Daten (Diebstahl/Entsorgung des Roboters). Mindestens: durch Passwort/Hardware-Binding gewrapptes DEK.

### 11.2 Mandanten- und Robotertrennung [V]

Harte Trennung durch eigenes Store-Verzeichnis und eigenen Schlüssel (VETO-F10). Innerhalb eines Stores sind Schlüssel `t:{tenant}:…` präfixiert; `TenantScopedStorage<S>` erzwingt das als Dekorator. Mandantenübergreifende Datenflüsse sind nicht vorgesehen.

### 11.3 Löschen mit Nachweis [V]/[Z]

**Drei Befehle, drei Stufen:**
1. **`delete` (Retire):** logisch ab `CommitSeq` unsichtbar; Bytes bleiben bis `erase`/Compaction.
2. **`erase` Stufe G1 (`gated`):** sofortige logische Unsichtbarkeit über **alle** Lesewege (Text, Vektor, Graph, Cache).
3. **`erase` Stufe G3 (`purged`/`sealed`):** Physische Entfernung aus aktiven Contextra-Dateien im `data_dir`: MemTables, SSTables, WAL-Segmente, Vektor-/Text-Segmente, Index-Snapshots, Graph. Kann `Purged` nicht erreicht werden, wird ein Fehler gemeldet (`DurabilityOutcomeUnknown`/`Degraded`) — **nie ein stiller Erfolg**.

**Löschnachweis (`DeletionProof`, Ed25519, Version 3):** enthält 32-Byte-Schlüssel, Payload (Quellen-Hash, Stufe, Zähler, Zeitstempel — **ohne Klartext**) und 64-Byte-Signatur; **extern prüfbar** ohne Zugriff auf Contextra. `SignatureVersion` ist über `TryFrom<u8>` typisiert und wird in `verify()` abgesichert. **INV-DELETION-1:** Nachweis erst nach vollzogener Bereinigung. Die Graph-Reparatur-Bescheinigung (`GraphRepairAttestation`) ist kryptografisch an den Nachweis gebunden.

**Werkzeuge:**
- `contextra delete <quelle> --report bericht.json`
- `contextra verify-erased <quelle-oder-text> --data-dir <pfad> --json`: byteweiser Plattenscan; Exit-Code `7` bei Funden, `0` bei 0 Treffern.

**Reserveplatz:** Löschen muss auch bei vollem Datenträger möglich sein (`RESERVE`, Kap. 3.1 R-10).

### 11.4 Garantiegrenze (verbindlich für alle Produkttexte)

Die Löschgarantie gilt **ausschließlich für aktive Dateien im `data_dir`.** **Nicht erfasst:** Dateisystem-Journals, Copy-on-Write-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-/eMMC-Wear-Leveling und Flash-Reste, Swap, Core-Dumps, Prozessspeicher bis zur Freigabe, externe Backups/Checkpoints, Caches externer Inferenzdienste. Ein Sprachgate in der Dokumentationsprüfung blockiert unzulässige Löschversprechen. Eine rechtliche Prüfung ersetzt das nicht.

### 11.5 MCP-Werkzeugschnittstelle [V]/[Z]

**Aktuell registriert (12):**
- Lesen (Standard): `contextra_search`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_erase_status`, `contextra_erase_dry_run`.
- Schreiben (`--allow-write`): `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`.
- Löschen (`--allow-erase` **und** `confirm: true`): `contextra_erase`.

**Geplant [Z]:** `contextra_recall` (Kontextblock mit Rahmung, Kap. 6.10.3), `contextra_compact`, `contextra_consolidate` (Schreibwirkung), `contextra_relate`/`relate_n_ary` (Graph).

**INV-MCP-CLASSIFY-1:** Jedes gelistete Werkzeug gehört explizit zu `ToolCategory ∈ {DatabaseRead, DatabaseWrite, CodeExecution, CloudEgress}`. Der Catch-all `CodeExecution` (fail-closed) darf nur für **unbekannte, nicht registrierte** Methoden greifen. Ein Test iteriert über alle Werkzeuge. **Bestätigungspflicht:** `forget`/`drop_collection`/`erase` lehnen ohne `confirm: true` ab; Nicht-Bool-Werte zählen als `false`. **Wenige sichtbare Werkzeuge** sind besser als viele (Agenten wählen sonst falsch).

**Standard-Policy der Sandbox:** Lesen erlaubt; Schreiben, Codeausführung und Cloudzugriff gesperrt; `max_execution_ms = 5000`.

### 11.6 Egress-Gateway und Datenabfluss [V]/[Z]

Grundsatz: **Im Roboterstandard verlässt nichts das Gerät.** Ist ein externer Dienst erlaubt, gilt:
- `EgressClassification ∈ {Allow, Block}`; `BlockReason ∈ {SensitivePattern, PolicyDenied, EgressPolicyDenied, ClassificationTimeout, InternalError}`. Klassifikations-Timeout 100 ms; Payload ≤ 65.536 B; Query ≤ 64 KiB.
- `EgressGuard`: Kosinus-Ähnlichkeitsschwelle **0,85** gegen geschützte Inhalte, Timeout 200 ms, Prüfung ab Payload ≥ 128 Byte.
- **Bulk-Exfiltration-Detektor** je Sitzung.
- **Type-State:** `GuardedPayload<Unsanitized → Sanitized>` erzwingt Sanitisierung auf Typebene.
- **Fail-closed:** Ist der Vektorindex für die Ähnlichkeitsprüfung nicht verfügbar, wird **blockiert**, nicht durchgelassen (testen!).
- **Audit-Trace (INV-EGRESS-AUDIT-1):** Jede Entscheidung erhält einen HMAC-Trace (`compute_audit_trace`); vollständige Trait-Integration in den produktiven Pfad ist Pflicht.
- **Pseudonymisierung:** Surrogat-Tokens ersetzen personenbezogene Werte vor dem Abfluss; `CloudResponseRehydrator::rehydrate` löst sie in der Antwort zurück auf.
- **Kopplung:** Ein PII-Treffer erzwingt `KvDeleteMode::CryptoShred`.

### 11.7 Prompt-Injection-Schutz [V]/[Z]

Treffer gelten **stets als untrusted Daten**, nie als Anweisung. Maßnahmen:
- Rahmung der Treffer mit inhaltsgebundener Marke (6.10.3); Schreib-/Lösch-Werkzeuge standardmäßig aus.
- **Guard:** `QuarantinePolicy ∈ {Strict (Standard), FlagOnly, Escalate}`; Phrasenfilter Englisch/Deutsch, Base64-Dekodierung bis Tiefe 2, NFC-Normalisierung, Platzhalter `[REDACTED: …]`.
- **Dokumentierte Grenze:** Kein Schutz gegen neuartige, unbekannte Formulierungen. Deshalb ist Prompt-Injection **kein** alleiniges Sicherheitsmittel; die Sicherheit beruht auf INV-ROB-1 (keine Aktorik aus Gedächtnisinhalt).

### 11.8 Sandbox (WASI) [V]

Handgeschriebene WASI-preview1-Hostfunktionen auf Wasmtime (ohne `wasmtime-wasi`, ohne `unsafe`). Grenzen: `max_module_size_bytes` 10 MiB, `max_output_bytes` 1 MiB, `max_stdin_bytes` 1 MiB; `clock_time_get` nur mit `allow_clock`; `random_get` prüft Offset/Länge mit `checked_add`; Fuel-Budget; Human-Approval für Schreibzugriffe. Ein optimierter Single-Copy-Datenpfad wird **nur** gebaut, wenn ein Benchmark den Kopieranteil als Engpass belegt.

### 11.9 Robotikspezifisches Bedrohungsmodell [E]

| Bedrohung | Beispiel | Gegenmaßnahme |
|---|---|---|
| **Wahrnehmungsvergiftung** | Manipuliertes Schild/QR-Code/Audio schreibt „Anweisungen“ ins Gedächtnis | `trust = Perceived`, nie automatisch `Verified` (INV-ROB-4); untrusted-Rahmung; Ratenbegrenzung; Anomalie-Erkennung auf Quellenebene |
| **Gedächtnisvergiftung über Zeit** | Wiederholte falsche Beobachtungen verschieben Wissen | Widerspruchsregister, Vertrauensrang, Quellen-Provenienz, Rückverfolgung und gezieltes Löschen nach `source_id` |
| **Physischer Zugriff** | Roboter gestohlen/entsorgt | Verschlüsselung at rest, Schlüssel nicht im Klartext auf dem Datenträger, `emergency_wipe` |
| **Datenabfluss** | Debug-Port, Logs, Telemetrie | Kein Netzwerkport im Kern; Logs ohne Inhalte; Egress-Gateway |
| **Aktorik aus Gedächtnis** | Erinnerung löst Bewegung aus | INV-ROB-1: Steuerebene prüft, Contextra liefert nur Daten |
| **Lieferkette** | Schadhafte Abhängigkeit | `cargo deny`, minimale Abhängigkeiten, gepinnte Toolchain |

### 11.10 Datenschutz im Haushalts- und Pflegebetrieb [E]

- **Zweckbindung und Aufbewahrung:** Personenbezogene Beobachtungen erhalten ein `retention`-Ziel (Startwert **[P]** 30 Tage) per Standard-TTL; Verlängerung nur durch Freigabe.
- **Privatzonen:** Orte (`place_id`) können als `no_record` markiert werden; Beobachtungen dort werden gar nicht erst geschrieben.
- **Betroffenenrechte:** Auskunft und Löschung **nach Person** (`erase` über `source_id`/Entität) inkl. abgeleiteter Zusammenfassungen und Graphkanten (Provenienz-Kaskade, 7.14) und Nachweis.
- **Compliance-Exporte** (Verarbeitungsverzeichnis nach Art. 30 DSGVO, BSI-Zuordnung, AVV-Entwurf nach Art. 28): vorhanden als Hilfsmittel, hinter dem Feature-Ring `Compliance`; vollständige Aktivierung erst mit dem ersten Pilotkunden. **Keine Rechtsberatung.**

### 11.11 Lizenz-/Aktivierungsbindung [Z]

Lizenzen gelten pro **Installation**, nicht nur pro Mandant. `SignedActivation{ring, installation_id_hash: [u8;32], expires_at_unix: i64, signature}` (Ed25519 über alle Felder). Prüfung `check_ring(ring)`:
1. `Fast` → immer `Ok` (INV-LICENSE-2), auch bei fehlender/korrupter Aktivierung.
2. Keine Aktivierung → `NotActivated`.
3. `installation_id_hash` ≠ lokale Kennung → `NotActivated` (kein Informationsleck).
4. Ungültige Signatur → `InvalidSignature`.
5. `now ≥ expires_at` → `Expired`.
6. Aktivierter Ring niedriger als angefragt → `NotActivated` (keine automatische Hierarchie nach oben).
7. Sonst `Ok`.
**Wichtig für Roboter:** Eine abgelaufene Lizenz darf **nie** Lesen, Löschen oder sicheres Beenden blockieren (nur neue Premium-Funktionen).

---

## 12. Missionen, Agentenschleife und Checkpoints (`contextra-agent`, `contextra-checkpoint`)

### 12.1 Missionsschleife [S]

Die Schleife `Checkpoint → Execute → Commit → Audit` führt mehrstufige Aufgaben (maximal 10.000 Schritte) mit Wiederanlauf nach Absturz. Contextra **führt keine Roboteraktionen aus** (INV-ROB-1); „Execute“ ruft registrierte Werkzeuge (Abfragen, Verdichtung, Export) auf. Die Schleife dient dazu, Gedächtnisarbeiten (Konsolidierung, Re-Embedding, Export, Re-Indexierung) **unterbrechbar und wiederaufnehmbar** zu machen.

### 12.2 Dead-Letter-Queue (DLQ) [S]

Schlägt ein Schritt endgültig fehl, landet er unter dem Schlüsselpräfix `dlq:` mit `push`, `drain`, `list`, `remove`. Vor jedem Wiederholungsversuch prüft `is_already_committed` die **Idempotenz** (kein doppeltes Anwenden). Zeitstempel kommen aus dem `Clock`-Port (nie `SystemTime`).

### 12.3 Budget-Reservierung (RAII) [S]

`reserve_tokens` reserviert Budget für einen Schritt. Wird die Reservierung ohne `settle()` fallengelassen (Absturz, Abbruch), werden die Token **automatisch und panikfrei erstattet.** Dasselbe Muster gilt für Energie- und Zeitbudgets der Reflexionsebene (INV-ROB-6) [E].

### 12.4 Checkpoints und Zeitreise [S]

- **`CheckpointGuard` (RAII):** muss über `commit` oder `rollback` finalisiert werden; bei Drop ohne Entscheidung erfolgt ein Rollback **ohne blockierendes I/O**.
- **`PinGuard`:** hält Sequenznummern für Zeitreise-Leser gepinnt (mit TTL, Kap. 5.6).
- **Persistenter Checkpoint-Store** mit `CheckpointManifest{meta, components, checksum}` und `verify()`.
- **Orphan-Registry:** verwaiste Checkpoints/Pins nach Absturz werden beim Start erkannt und aufgeräumt.
- **Hardlink-Cloner:** Checkpoints entstehen per Hardlink-Klon der unveränderlichen SSTables. Es gibt **bewusst keinen Kopier-Ersatz** oberhalb von Dateisystem-Link-Grenzen (z. B. 1023 Links unter Windows); er wird nur bei validiertem Bedarf ergänzt.
- **Zeitreise-Abfrage** [E]: `search_at(query, k, seq)` und `explain_at(seq)` beantworten „Was wusste der Roboter am Montag um 14 Uhr?“ — die Grundlage für Vorfallanalyse („Blackbox-Schreiber“) und für reproduzierbare Fehlersuche.
- **Löschsperre bei Wiederherstellung (fail-closed) [Z]:** Ein Restore darf bereits **gelöschte** Daten nicht wiederbeleben. Der Restore-Pfad prüft das Tombstone-Manifest (Format 8) und stellt erst danach her. **Bis zum Formatschnitt bleibt der Checkpoint-Pfad im Produktpfad inaktiv** (kein Standardbestandteil).

### 12.5 Flotte und Synchronisation [Z], zurückgestellt

Nicht Teil von 1.0. Vorbereitet: ein Änderungsstrom über `WalObserver` (Schutz durch **Circuit-Breaker je Beobachter**, Zähler verworfener Ereignisse, Fail-Open bei Timeout) und das Exportformat (12.6). Reaktivierungsbedingung: konkreter Mehrroboter-Bedarf eines Pilotpartners. Horizontales Sharding und P2P-Sync bleiben außerhalb des Umfangs.

### 12.6 Export und Import (Wissenstransfer) [E]

Ein selbstbeschreibendes **Exportformat v1** (Manifest mit Versions-/Formatfeldern und Prüfsummen, je Collection zeilenweise Datensätze) dient (a) Backup, (b) Migration beim Formatschnitt, (c) Wissenstransfer zwischen Robotern. **Standard: nur `world`/`rules`/`skills` exportierbar; `episodes`/`dialog` nur mit ausdrücklicher Freigabe** (Datenschutz). Import prüft Herkunft, Format, Prüfsummen und **markiert importierte Einträge mit `source_kind = Import` und `trust = Perceived`**, bis sie bestätigt werden (INV-ROB-4). Ein Export enthält keine Schlüssel.

---

## 13. Robotik-Integration [E]

### 13.1 Schnittstellen im Überblick

| Schnittstelle | Zielgruppe | Prinzipien |
|---|---|---|
| Rust-Fassade `contextra` | Rust-Anwendungen | Alle Aufrufe deadline-fähig, Ergebnisse mit Provenienz |
| **C-ABI** `contextra-ffi` | C/C++-Robotiksoftware | Undurchsichtige Handles, Fehlercodes statt Ausnahmen, kein Panic über die Grenze (Panic → Abbruchpolitik `abort` wird vermieden, weil Produktionscode panikfrei ist), explizite Pufferbesitzverhältnisse, `contextra_abi_version()`, Semver für Symbole |
| Python `contextra-py` | Prototyping, Auswertung | Dünn, keine eigene Logik |
| **ROS-2-Brücke** | ROS-2-Systeme | Siehe 13.3 |
| CLI | Betrieb, Diagnose | `ingest`, `search`, `delete`, `verify-erased`, `doctor`, `wal inspect`, `eval` |
| MCP (stdio) | KI-Agenten | Standardmäßig nur lesend (11.5) |

### 13.2 Kernoperationen (Entwurf der C-Signaturen)

```c
typedef struct ctx_store ctx_store;                       // undurchsichtig
typedef enum { CTX_OK = 0, CTX_DEGRADED, CTX_DEADLINE, CTX_REJECTED, CTX_ERR_IO, CTX_ERR_FORMAT, ... } ctx_status;

ctx_status ctx_open (const ctx_config* cfg, ctx_store** out);
ctx_status ctx_observe(ctx_store*, const ctx_observation* obs, uint32_t deadline_ms);    // asynchron eingereiht, nie blockierend (INV-ROB-2)
ctx_status ctx_recall (ctx_store*, const ctx_query* q, uint32_t deadline_ms, ctx_result** out);
ctx_status ctx_relate (ctx_store*, const ctx_event* e);                                  // Hyperkante/Ereignis
ctx_status ctx_erase_subject(ctx_store*, const char* source_id, ctx_erase_report* rep);
ctx_status ctx_prepare_shutdown(ctx_store*, uint32_t deadline_ms);                       // Notabschaltung (13.5)
ctx_status ctx_close  (ctx_store*);
void       ctx_result_free(ctx_result*);
```
Jedes `ctx_result` enthält: Treffer mit Text, Quelle, Zeit, Vertrauensstufe, Score, Provenienz je Signal, `confidence`, `abstain`, `degraded_signals`, `deadline_hit`.

### 13.3 ROS-2-Brücke [E]

Ein eigener, als **Lifecycle-Knoten** ausgeführter Prozess `contextra_node`:
- **Eingang:** Topic `/contextra/observations` (QoS: best-effort, keep-last mit begrenzter Tiefe — Verlust ist hier ausdrücklich erlaubt und wird gezählt).
- **Dienste:** `/contextra/recall`, `/contextra/search`, `/contextra/erase_subject`, `/contextra/export`. Jeder Dienst trägt ein `deadline_ms`.
- **Diagnose:** Veröffentlicht `diagnostic_msgs` (PressureLevel, Warteschlangentiefe, Schreibverstärkung, Drift-Status, Verwerfungszähler).
- **Zeit:** Mappt ROS-Zeit auf die monotone Roboter-Uhr (`boot_id`, `mono_ns`); Zeitsprünge der ROS-Uhr verfälschen Decay nicht.
- **Echtzeit:** Läuft in eigenem Prozess/Executor **getrennt von Echtzeit-Threads**; keine gemeinsamen Locks mit der Steuerung.

### 13.4 Adapter aus dem Wahrnehmungs- und Aufgabenstack [E]

| Quelle | Wird zu |
|---|---|
| Objekterkennung (Klasse, Konfidenz, Pose) | `Observation{source_kind=Sensor, labels, pose, confidence}` + Entität/Kante `LOCATED_IN` |
| Sprachverstehen (Transkript, bereits berechnet) | `Dialog`-Beobachtung, `trust = HumanProvided` falls Nutzeraussage |
| Verhaltensbaum/Zustandsautomat (Start, Ende, Erfolg, Fehlschlag) | `Action`/`Outcome`-Beobachtung + Hyperkante `PLATZIERT`/`AUSGEFÜHRT` |
| Selbstdiagnose (Fehlercode, Verschleißwert) | `Self`-Beobachtung, `importance` nach Schwere |
| Menschliche Anweisung („merk dir…“) | `human_flag = 1`, `trust = HumanProvided`, optional `pinned` |

**Embeddings:** Berechnung außerhalb von Contextra (eigener Prozess/Beschleuniger). Micro: kein Embedder (BM25-only) oder sehr kleines Modell; Edge/Base: lokaler Dienst. Fehlt der Embedder, läuft die Suche degradiert weiter (V).

### 13.5 Betrieb am Roboter [E]

- **Dateisystem:** Linux (aarch64/x86_64), ext4 oder vergleichbar; `data_dir` auf **eigener, beschreibbarer Partition** (Systempartition darf schreibgeschützt sein).
- **Notabschaltung:** Ein Spannungsabfallsignal ruft `ctx_prepare_shutdown`: laufende Gruppe committen, Reflexion stoppen, `fsync`, sauberes Schließen. Auch ohne dieses Signal bleibt der Store durch WAL-Recovery konsistent (5.3).
- **Wächter/Neustart:** Contextra stellt eine Health-Abfrage (`doctor`) bereit; ein Systemwächter kann bei `Poisoned` neu starten (Recovery).
- **Speicherauslastung:** `max_ram_mb` ist ein **hartes Budget**; Überschreitung löst Eviction/Degradation aus, nicht Out-of-Memory.
- **Uhr:** Kaltstart ohne verlässliche Wanduhr ist Normalfall (4.2).

### 13.6 Beobachtbarkeit [Z]

`MetricsSink` ist in jeden Commit-, Such- und Rebuild-Pfad eingebunden. **Pflichtmesspunkte:** Commit-Latenz, Suchlatenz je Signal, Rebuild-Dauer, Backpressure-Level, Checkpoint-Dauer, DLQ-Tiefe. **Robotik-Zusatz [E]:** Schreibverstärkung, verworfene Beobachtungen je Grund (Rate, Priorität, Habituation), Anteil `degraded`/`deadline_hit`, Konsolidierungsausbeute, Drift-Status, Energie je Operation (falls messbar), Flash-Verbrauch (Bytes/Tag). Export als Diagnosewerte/OpenMetrics. **Ohne diese Instrumentierung ist keine der Latenz-/Determinismuszusagen überprüfbar.**

### 13.7 Konfiguration

Profilbasiert (Kap. 2.5) über eine TOML-Datei plus `CONTEXTRA_*`-Umgebungsvariablen. Jede Konfiguration wird **beim Öffnen validiert** (z. B. Löschnachweis + `TombstoneOnly` → `KvDeleteMismatch`); ungültige Kombinationen verhindern den Start statt still zu degradieren.

### 13.8 Replay- und Simulationswerkzeug (zentral für Nachweis) [E]

`contextra eval` und ein **Replay-Harness** spielen aufgezeichnete Beobachtungsprotokolle (reale Roboterlogs) deterministisch in einen frischen Store ein — mit `ManualClock` und festen Seeds — und führen danach Prüffragen (Goldset) aus. Damit lassen sich ohne Roboter: (a) alle Algorithmen gepaart vergleichen (Gates), (b) 30-Tage-Betrieb in Minuten simulieren (Wachstum, Decay, Verdichtung, Drift), (c) Fehler reproduzieren. **Dieses Werkzeug ist das wichtigste Vertrauensmittel gegenüber einem Robotik-Partner**, weil es Messungen auf dessen eigenen Daten erlaubt.

---

## 14. Qualitätssicherung und Abnahme

### 14.1 Teststiefe nach Risiko

| Risiko | Bereich | Mindestverfahren |
|---|---|---|
| **Kritisch** | WAL, Recovery, Manifest, Löschkern, Krypto | Fehlerinjektion (`CrashVfs`) an jedem Byte-Offset, Property-Tests, Loom (Nebenläufigkeit), Mutationstests |
| **Hoch** | `DeletionProof`, HNSW-Recall, Sichtbarkeit (MVCC), SSI | Differenztests, Property-Tests, Referenzimplementierungen |
| **Mittel** | Graph-Algorithmen, Fusion, Kalibrierung | Differenztests gegen naive Referenz, Goldset-Messung |
| **Niedrig bis zur Validierung** | Kognition, adaptive Schicht | Replay über reale Logs (Gate G4) |

### 14.2 Testarten

- **Einheits- und Property-Tests** (z. B. `proptest`): Invarianten wie „Sichtbarkeit ist monoton“, „`erase` hinterlässt 0 Treffer“.
- **Differenztests:** SIMD-Kern vs. Skalar; ACORN vs. naive gefilterte Suche; Block-Max-WAND vs. erschöpfende BM25-Auswertung (Ergebnis **identisch**); Forward-Push vs. Power-Iteration (Abweichung ≤ ε-Schranke); DiBuD vs. volle RRF.
- **Fehlerinjektion:** `fsync`-EIO, ENOSPC (Flush, WAL, Compaction), abgerissene WAL-Enden, Manipulation einzelner Bytes, Neustart an beliebigen Stellen. Fehlercode darf nicht im Release-Binary vorhanden sein (Prüfung `check_release_without_fault_code`).
- **Nebenläufigkeit:** Loom für Lock-Ordnung/Atomics; Stresstests mit Schreiblast + langem Snapshot (SSI bleibt verfügbar).
- **Unsafe-Prüfung:** Miri auf den zwei Unsafe-Inseln.
- **Mutationstests:** `cargo-mutants`, beginnend mit Tier-0-Crates (`crypto`, `store`).
- **Fuzzing:** WAL-/CSG2-/SSTable-Parser, C-ABI-Eingaben, Filter-AST.
- **Dauerlauf (Soak):** simulierte 30–90 Betriebstage über Replay; geprüft: Speicherwachstum, Compaction-Stabilität, Latenzdrift, Flash-Schreibvolumen.
- **Stromausfalltest** (5.3) als Release-Gate.
- **End-to-End:** gegen das Release-Binary ohne Testfeatures.

### 14.3 Vertikale Pfadtests über die Fassade (Pflicht vor jedem Release)

1. Einfügen → Hybridsuche (PID-Pool) → Rerank.
2. Löschen → Widerruf → Neustart → Lesen scheitert nachweislich → Nachweis über alle Schichten verifizierbar (`verify-erased`).
3. Schreiblast + langer Snapshot → SSI bleibt verfügbar.
4. Absturz zwischen Index- und Storage-Commit → kein inkonsistenter Zustand.
5. **Robotik [E]:** Beobachtungsflut (Ratenspitze) → Warteschlange begrenzt, P0 nie verworfen, Steuerebene nie verzögert (gemessen).

### 14.4 Fehlerbehandlungsprotokoll

Jeder Fix benennt seine **Ursachenklasse** und erhält einen Regressionstest **auf Ursachenebene**, nicht nur am Symptom.

### 14.5 Abnahmekriterium „IST = SOLL“

Ein Punkt gilt erst als umgesetzt, wenn (1) sein Reifegrad ≥ G2 ist, (2) sein Test in der CI als **Pflicht-Check** läuft, (3) seine Invariante im Register (3.2/3.3) steht, (4) ein vertikaler Pfadtest ihn über die Fassade erreicht und (5) die Prüfungen `cargo test --workspace`, `cargo clippy --all-targets -- -D warnings`, Loom-, Miri- und Fehlerinjektionstests **tatsächlich ausgeführt** wurden — nicht nur spezifiziert.

### 14.6 Dokumentations-Wahrheits-Gate [Z]

Vor jedem Merge einer Spezifikationsänderung prüft ein automatischer Abgleich, dass genannte Konstanten, Standardwerte und Signaturen noch mit dem Code übereinstimmen. Zahlen in diesem Dokument (z. B. `k = 60`, `m = 16`, `MAX_INTEGRAL = 10,0`) sind durch dieses Gate abgesichert; Werte mit **[P]** sind davon ausgenommen und müssen als Startwerte erkennbar bleiben.

### 14.7 Messmethodik [Z]

- **Goldset:** ≥ 50 Fragen als Mindestgröße für Smoke-Gates; für Qualitätsvergleiche **statistisch dimensioniert.** Für Δ nDCG@10 = 0,02 sind bei gepaarter Varianz üblicherweise mehrere Hundert Anfragen nötig (Richtwert 450–800 **[P]**, per Power-Analyse bestätigen); schmale Fragetyp-Teilmengen benötigen entsprechend mehr.
- **Gepaarte Tests** (gleiche Anfragen, zwei Verfahren), Signifikanz mit Mehrfachtest-Korrektur (Benjamini–Hochberg), Effektgröße vor p-Wert.
- **Messgrößen:** nDCG@10, Recall@k, MRR, Latenz p50/p95/p99, RSS, Energie je Operation, Schreibverstärkung, Rekonstruktionsfehler der Verdichtung, Kalibrierfehler (ECE).
- **Ehrlichkeit:** Ergebnisse auf synthetischen Daten gelten nur als G2-Nachweis; G3/G4 erfordern reale Roboterdaten oder deren Replay.

---

## 15. Evidenz-Gates je Funktion (Freigabekriterien)

Alle Schwellen sind **[P]**: Startwerte, die der erste Pilot bestätigen oder anpassen muss. Die Baseline ist immer die **einfachere Alternative**.

| Funktion | Baseline | Metrik | Freigabeschwelle (G3) |
|---|---|---|---|
| **HNSW** | Flat (exakt) | Recall@10, Latenz | Recall@10 ≥ 0,95 bei `ef 64` **und** ≥ 5× schneller ab 100k Vektoren |
| **SQ8** | Vollpräzision | Recall@10, RAM | Verlust ≤ 0,01 Recall@10 (mit exaktem Rerank), RAM ≈ 4× kleiner |
| **RaBitQ** | SQ8 | Recall@10, RAM | Verlust ≤ 0,01 Recall@10, ≥ 4× kleiner als SQ8 |
| **DiskANN** | HNSW | RAM, Latenz | Hält `max_ram_mb` ein, p95 ≤ Zielwert des Profils |
| **ACORN** | Nachfilterung | Recall@10 bei Selektivität < 5 % | ≥ +0,05 Recall, p95 ≤ 2× |
| **Adaptives `ef`** | Festes `ef 64` | Recall, Latenz | Gleicher Recall, ≥ 20 % weniger Distanzberechnungen |
| **BM25F** | BM25 | nDCG@10 | ≥ +0,02 |
| **Block-Max-WAND** | Erschöpfend | Ergebnisgleichheit, Latenz | Identisch, ≥ 2× schneller bei 100k |
| **RRF (Hybrid)** | Bestes Einzelsignal | nDCG@10 | ≥ +0,02 |
| **DiBuD** | Volle RRF | Top-10-Übereinstimmung | ≥ 99 % identisch, ≥ 30 % weniger Zugriffe |
| **Replicator-Gewichte** | Feste Gewichte | nDCG@10 | ≥ +0,02 in 10.000 Schattenanfragen |
| **Kalibrierung** | Rohscores | ECE | ECE ≤ 0,05 |
| **Abstention** | Keine | Anteil richtiger „weiß nicht“ | AUROC ≥ 0,80; Rate falscher Ablehnung ≤ 5 % |
| **Cross-Encoder-Rerank** | Fusion | nDCG@10, Latenz | ≥ +0,02 bei Latenz in Klassenbudget |
| **Multi-Step** | Einzelrunde | Antwortrichtigkeit auf Mehrschritt-Fragen | ≥ +0,05 |
| **Graph-Signal** | Ohne Graph | nDCG@10 auf Mehr-Entitäten-Fragen | ≥ +0,02 |
| **PPR/Forward-Push** | Hops | nDCG@10 | ≥ +0,02 |
| **TL-HFD** | Forward-Push | nDCG@10 und Jaccard | ≥ +0,02 **und** Jaccard ≥ 0,85 |
| **APPRH** | Forward-Push | Gate-Serie | 10 von 20 aufeinanderfolgend bestanden (Hysterese) |
| **PathRAG** | Hops-BFS | Richtigkeit auf Ursache-Wirkung-Fragen | ≥ +0,05 |
| **Leiden/Community-Boost** | Ohne Boost | nDCG@10 | ≥ +0,01 und kein Latenznachteil |
| **Edge-Reinforcement** | Statische Gewichte | nDCG@10 über 30 simulierte Tage | ≥ +0,01 ohne Gewichtsüberlauf |
| **Perkolation** | Ohne | Anteil großer Zusammenhangskomponente | Bleibt ≥ 0,9 nach 30 simulierten Tagen Vergessen |
| **Decay** | Kein Vergessen | Speicherwachstum, Rekonstruktionsfehler | Wachstum begrenzt (Plateau), Fehler ≤ 2 % |
| **Habituation** | Kein Filter | Speichereinsparung, Recall | ≥ 50 % weniger Schreibvolumen bei ≤ 1 Pp Recall-Verlust |
| **Konsolidierung** | Keine | Rekonstruktionsfehler, Speicher | ≥ 5× weniger Episoden bei Fehler ≤ 3 % |
| **GASP** | Ohne Prüfung | Rate unbelegter Aussagen | ≥ 50 % Reduktion unbelegter Aussagen |
| **PID-Regler** | Fester Pool | p95-Latenz, nDCG@10 | p95 ≤ Sollwert in ≥ 95 % der Fenster, nDCG ≥ Festpool − 0,01 |
| **LinUCB / FC-TS** | `Cascade`-Regeln | Kosten bei gleicher Qualität | ≥ 20 % Energie-/Zeitersparnis bei ≤ 1 Pp Qualitätsverlust über ≥ 1.000 Entscheidungen |
| **RIE-Greedy** | Globales Profil | Nutzerzufriedenheit | ≥ +0,05 auf Personalisierungsfragen |
| **IPS** | — | Schätzfehler | Offline-Schätzung weicht ≤ 10 % von Online-A/B ab |
| **Drift-Wächter** | Feste Schwellen | Fehlalarmrate, Erkennungsverzug | ≤ 1 Fehlalarm je 7 Tage (stabiler Replay); Erkennung eingespielten Drifts ≤ 200 Entscheidungen |
| **KV-Prefix-Cache** | Ohne Cache | Zeit bis zum ersten Token | ≥ 30 % schneller bei ≥ 50 % Präfixtreffern |
| **KIVI-2-Bit** | KV in FP16 | Antwortqualität, KV-Größe | Verlust ≤ 1 Pp, ≥ 3× kleiner |
| **Aufmerksamkeits-Eviction** | Älteste zuerst | Antwortqualität bei Budgetgrenze | ≥ +1 Pp |
| **CLM-Scratchpad** | Anhängender Kontext | Tokenverbrauch, Aufgabenerfolg | ≥ 30 % weniger Tokens ab 100 Schritten, gleicher Erfolg |
| **Query-Rewriter** | Ohne | nDCG@10 | ≥ +0,02 |

**Kernregel:** Eine Funktion, die ihr Gate nicht besteht, bleibt **aus** und wird nicht als Merkmal beworben — auch wenn sie „klug“ ist.

---

## 16. Feature-Flag-Matrix und Ausgangsstand

Legende Ausgangsstand: **[V]** vorhanden und geprüft · **[S]** vorhanden, statisch geprüft · **[W]** aus der Historie wiederherzustellen · **[Z]** neu zu bauen. Defaults je Profil: ● an · ○ aus · — nicht verfügbar.

| Funktion | Flag | Ausgangsstand | Micro | Edge | Base | Regulated |
|---|---|---|---|---|---|---|
| LSM-Store, WAL, Recovery | (Kern) | [V] | ● | ● | ● | ● |
| Löschkern, `verify-erased` | (Kern) | [V] | ● | ● | ● | ● |
| BM25 + Analyzer | (Kern) | [V] | ● | ● | ● | ● |
| Flat-Vektorsuche | (Kern) | [V] | ● | ● | ● | ● |
| HNSW | `hnsw` | [V] | ○ | ● | ● | ● |
| SQ8 | `sq8` | [V] | ● | ● | ● | ● |
| RaBitQ | `experimental-rabitq` | [W] | — | ○ | ○ | ○ |
| DiskANN | `experimental-diskann` | [S] | — | ○ | ○ | ○ |
| ACORN / Scope | `experimental-predicate-augmented-search` | [V] | — | ● | ● | ● |
| Adaptives `ef` | `adaptive-ef` | [W] | — | ○ | ○ | ○ |
| BM25F | `bm25f` | [S] | ○ | ○ | ○ | ○ |
| RRF | (Kern der Hybridsuche) | [V] | ● | ● | ● | ● |
| DiBuD | `dibud` | [W] | ○ | ○ | ○ | ○ |
| Kalibrierung (Platt/Isotonic/Conformal) | `calibration` | [W] | ○ | ● | ● | ● |
| Abstention | `abstention` | [Z] | ○ | ○ | ● | ● |
| Rerank (Cross-Encoder) | `rerank` | [S] | — | ○ | ○ | ○ |
| Multi-Step | `multistep` | [W] | — | ○ | ● | ● |
| Wissensgraph (CSR, Kanten) | `graph` | [W] | — | ○ | ● | ● |
| Hyperkanten | `graph-hyperedges` | [W] | — | ○ | ● | ● |
| PPR/Forward-Push | `graph-ppr` | [V] | — | ○ | ● | ● |
| PathRAG | `graph-pathrag` | [W] | — | — | ○ | ○ |
| TL-HFD / APPRH | `tl-hfd` / `apprh-diffusion` | [W] | — | — | ○ (Schatten) | ○ (Schatten) |
| Leiden | `graph-communities` | [W] | — | — | ○ | ○ |
| Edge-Reinforcement | `edge-reinforcement` | [W] | — | — | ○ | ○ |
| Perkolation | `graph-connectivity-health` | [W] | — | ○ | ● | ● |
| Decay / Adaptiver Decay | `decay` | [W] | ● | ● | ● | ● |
| Habituation | `habituation` | [E] | ● | ● | ● | ● |
| Konsolidierung (Stufe 1) | `consolidation` | [W] | ○ | ● | ● | ● |
| Konsolidierung (Stufe 2/3, LLM) | `consolidation-llm` | [W] | — | — | ○ | ○ |
| GASP-Validator | `gasp` | [S] | — | ○ | ● | ● |
| CLM-Scratchpad | `clm-scratchpad` | [Z] | — | ○ | ○ | ○ |
| PID-Regler / Homöostat | `adapt-pid` | [W] | ○ | ● | ● | ● |
| LinUCB / Sherman–Morrison | `adapt-linucb` | [W] | — | — | ○ | ○ |
| Flow-Corrected Thompson | `adapt-fcts` | [W] | — | — | ○ | ○ |
| RIE-Greedy | `adapt-rie` | [W] | — | — | ○ | ○ |
| Off-Policy (IPS) | `adapt-ips` | [W] | — | — | ○ | ○ |
| Drift (Lyapunov/Catoni) | `adapt-drift` | [W] | — | ○ | ● | ● |
| Replicator-Gewichte | `replicator` | [W] | — | — | ○ | ○ |
| KV-Prefix-Cache | `kv-cache` | [S] | — | ○ | ○ | ○ |
| KIVI-2-Bit / Eviction | `kv-kivi` | [W] | — | — | ○ | ○ |
| SIEVE / S3-FIFO-Cache | `sieve-cache` | [V] | ○ | ● | ● | ● |
| WAL-HMAC, Audit-Kette | `wal-hmac` | [V] | — | ○ | ○ | ● |
| Löschnachweis (Ed25519) | `deletion-proof` | [V] | — | — | ○ | ● |
| Crypto-Shredding (KV) | `crypto-shred` | [S] | — | ○ | ● | ● |
| Egress-Gateway | `egress` | [S] | — | — | ○ | ○ |
| WASI-Sandbox | `sandbox` | [V] | — | ○ | ○ | ○ |
| MCP-Server | `mcp` | [V] | — | ● | ● | ● |
| C-ABI / ROS-2-Brücke | `ffi` / `ros2` | [Z] / [E] | ● | ● | ● | ● |
| Compliance-Exporte | `compliance` | [S] | — | — | — | ○ |
| Replay-/Eval-Werkzeug | `eval` | [E] | ● | ● | ● | ● |

---

## 17. Offene Entscheidungen (mit Empfehlung und Termin)

| # | Entscheidung | Optionen | Empfehlung | Termin |
|---|---|---|---|---|
| E-1 | **Robotik-Vertikal** | Service/Pflege · Logistik · Inspektion · Landwirtschaft | **Genau eines**, danach Zielhardware R2 und Prüfkorpus festlegen | Tag 90 |
| E-2 | **Lizenzmodell** | Dual (AGPLv3 + kommerzielle OEM-Lizenz) · permissiv · Source-available | Mit Pilotpartnern klären: Eingebettete Auslieferung unter AGPL stößt bei vielen Herstellern auf Vorbehalte; eine kommerzielle Lizenz muss von Anfang an angeboten werden. (Keine Rechtsberatung.) | vor 1.0 |
| E-3 | KV-Cache-Kopplung | Neuer Port in `contextra-ports` · dokumentierte Ausnahme | Neuer Port | vor Aktivierung `clm-scratchpad` |
| E-4 | `DocId`-Breite | Nur 64 Bit · 128 Bit mit Migration | 64 Bit + dokumentierte Nichtunterstützung der Migration | vor Format 8 |
| E-5 | Auto-Extraktion im Profil `Regulated` | an · aus | **aus** | vor Pilot Pflege/Medizin |
| E-6 | Lizenzbindung | `tenant_id` · `installation_id_hash` · beides | `installation_id_hash` ergänzen | vor 1.0 |
| E-7 | Standard-Embedding-Modell | je Profil | Nach Messung auf Roboterkorpus; Lizenz prüfen | vor G3 |
| E-8 | Analyzer-Standard | Deutsch · Englisch · mehrsprachig | Je Collection wählbar; Englisch+Deutsch ausliefern | vor Pilot |
| E-9 | ROS-2-Brücke im selben Repository? | ja · eigenes Repository | Eigenes Repository (andere Release-Zyklen, andere Abhängigkeiten) | vor Bau |
| E-10 | Löschsperre bei Restore | sofort · mit Format 8 | Mit Format 8 | Formatschnitt |

---

## 18. Umsetzungsreihenfolge (Phasen mit Ausstiegskriterien)

Grundsatz: **Erst ein felsenfester, einfacher Kern, im Einsatz belegt — dann Schicht für Schicht die Intelligenz, jeweils mit Messung.** Keine Phase beginnt, bevor die vorige ihr Ausstiegskriterium erfüllt.

| Phase | Inhalt | Ausstiegskriterium |
|---|---|---|
| **0 Stabilisieren** | Offene Fehler auf `store_format = 7` beheben (u. a.: `TenantId::default()` entfernen, doppelte Kerntypen vereinen, Überlauf in `TokenBudget`, Lesepfad auf `pread` + Block-Cache, Löschpfad-Reste), Lieferkette bereinigen, Gates grün | `cargo test`, Clippy-Zero-Panic, `cargo deny` grün; Stromausfalltest an jedem Byte-Offset bestanden |
| **1 Kern-MVP** | Store, BM25, Flat/SQ8, Beobachtungsschema, Habituation, Decay (feste Halbwertszeit), Fassade, **C-ABI**, **Replay-/Eval-Werkzeug**, Metriken, Formatschnitt 8 | Messung auf Robotik-Referenzgerät R2: RSS-, Kaltstart-, Latenzziele; 30-Tage-Replay stabil; **Demo mit realem Roboterlog eines Pilotpartners** |
| **2 Vektor und Fusion** | HNSW, ACORN, Scope, RRF, Kalibrierung, Abstention, `recall`-Packer | Gates aus Kap. 15 für HNSW/ACORN/RRF/Kalibrierung bestanden |
| **3 Weltmodell** | Graph (CSR, Kanten, Hyperkanten), Extraktor, PPR/Forward-Push, PathRAG, Löschkaskade | Graph-Signal-Gate (+0,02 nDCG@10 auf Mehr-Entitäten-Fragen) und PathRAG-Gate bestanden |
| **4 Reflexion** | Schlafzyklus (Stufe 1), Leiden, Perkolation, Edge-Reinforcement, GASP, adaptiver Decay | Rekonstruktionsfehler ≤ 3 %, Speicherplateau im 90-Tage-Replay |
| **5 Adaptivität** | PID/Homöostat (zuerst), Drift-Wächter, dann Bandits (LinUCB, FC-TS), RIE, IPS — **alle zuerst im Schattenmodus** | Gates aus Kap. 15 bestanden; ≥ 14 Tage Feldvalidierung (G4) |
| **6 Erweiterungen** | DiskANN, RaBitQ, KV-Cache/KIVI/Eviction, CLM-Scratchpad, TL-HFD/APPRH, Flotte/Export | Jeweils eigenes Gate; Flotte nur bei konkretem Bedarf |

### 18.1 Wiederherstellung entfernter Funktionen aus der Projekthistorie

Alle in diesem Dokument mit **[W]** gekennzeichneten Funktionen existierten im Quellcode und sind über die Git-Historie auffindbar. Rezept:
```
git log --all -S"<Symbolname>" --format='%h %ad %s' --date=short -- crates     # wann taucht das Symbol auf/verschwindet?
git show <entfernender-Commit>^:<pfad/zur/datei.rs>                              # Stand unmittelbar VOR der Entfernung
git checkout <entfernender-Commit>^ -- <pfad/zum/modul/>                         # Modul in den Arbeitsbaum zurückholen
```
Anhaltspunkte aus der Historie (Datum jeweils 2026):
| Baustein | Erstmals im Code | Letzter bekannter Stand / Entfernung |
|---|---|---|
| PathRAG | 07.09. (`427ee770d`) | Entfernung des Graph-Moduls am 10.12. (`a620e5558`, Hyperkanten, Community, PathRAG, Kaskade, Perkolation) — Stand davor: `a620e5558^` |
| Leiden-Communities | 16.09. (`f4dfa1c23`) | wie oben (`a620e5558`) |
| LinUCB/Bandit-Routing | 13.09. (`034facefe`) | zuletzt erwähnt 27.11. (`216e9a2f8`) |
| RaBitQ | 18.09. (`1ad868de6`) | zuletzt erwähnt 07.12. (`d73cbe0c8`) |
| Gesamtstand vor großen Umbauten | — | Marken (Tags) `archiv/v0`, `park/EP1`…`park/EP6` (Stand 15.10.) |

**Vorgehen je Baustein:** (1) Stand zurückholen, (2) auf aktuelle Typen (`CommitSeq`, `ChunkSlot`, `Clock`/`Rng`-Ports) portieren, (3) Tests wiederherstellen, (4) hinter Flag, G1 → G2, (5) Messung, (6) Gate. **Nie** mehrere Bausteine gleichzeitig zurückholen.
