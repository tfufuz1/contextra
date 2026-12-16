# Contextra — Soll-Spezifikation für autarkes Robotik-Langzeitgedächtnis

**Version 9.0 · Stand: 2026-12-16 · Status: Freigabeentwurf · Sprache: Deutsch**

Dieses Dokument ist vollständig und eigenständig. Es beschreibt ausschließlich den **Soll-Zustand**: Architektur, Verhalten, Datenformate, Algorithmen, Schnittstellen, Invarianten, Qualitätsnachweise und Abnahmekriterien, die für Bau, Test und Freigabe nötig sind. Es enthält keine Statusberichte; wo ein Soll-Element noch nicht erfüllt ist, ist das durch seine Freigabestufe (Kap. 0.4) ausgedrückt, nicht durch Beschreibung eines Ausgangszustands.

---

## 0. Geltung und Konventionen

### 0.1 Verbindlichkeit

| Schlüsselwort | Bedeutung |
|---|---|
| **MUSS / DARF NICHT** | Zwingend. Verletzung = Abnahme nicht bestanden. |
| **SOLL / SOLL NICHT** | Regelfall. Abweichung nur mit schriftlicher Begründung im Entscheidungsregister. |
| **KANN** | Optional. |

### 0.2 Parameterklassen

| Kürzel | Bedeutung |
|---|---|
| **[F]** | Festlegung. Der Wert ist Teil des Vertrags; eine Änderung erfordert neue Spezifikationsversion. |
| **[P]** | Startwert. Begründet gewählt, muss am Referenzkorpus kalibriert werden, bevor das zugehörige Freigabegate bestanden ist. Die Bedeutung des Parameters ist [F]; nur der Zahlenwert ist [P]. |

### 0.3 Profile

Vier Deployment-Profile (Kap. 2.5): **Micro**, **Edge** (Standard), **Base**, **Regulated**. Jede Anforderung gilt für alle Profile, sofern nicht ausdrücklich anders angegeben.

### 0.4 Freigabestufen je Funktion

Jede Funktion durchläuft diese Stufen; keine darf übersprungen werden.

| Stufe | Name | Bedingung |
|---|---|---|
| **G0** | Skelett | Typen und Signaturen vorhanden, kein Verhalten. |
| **G1** | Implementiert | Verhalten vorhanden, hinter Feature-Flag, Default aus. |
| **G2** | Geprüft | Unit-, Property-, Differenz- und Fehlerinjektionstests grün; Invarianten getestet. |
| **G3** | Gemessen | Gepaarte Messung auf dem Referenzgerät gegen die einfachere Baseline; Gewinn ≥ Schwelle (Kap. 15). |
| **G4** | Feldvalidiert | ≥ 14 Tage Betrieb oder Replay realer Logs ohne Regression; Schattenbetrieb ohne unerklärte Abweichung. |
| **G5** | Standard | Default an im jeweiligen Profil. |

**Grundregel:** Keine Funktion wird Default, bevor sie gegen die einfachere Alternative gemessen gewonnen hat.

### 0.5 Ehrlichkeitsregeln für Produkttexte

1. Literatur-Leistungszahlen sind keine Contextra-Messwerte und dürfen nicht als solche kommuniziert werden.
2. Eine Funktion unter G3 darf nicht als produktionsreif beworben werden.
3. Die Löschgarantie gilt nur im Umfang von Kap. 10.6.
4. Robotik-spezifische Festlegungen sind bis zur Bestätigung durch einen Pilotpartner am realen System Vorschläge.

---

## 1. Ziel, Problem, Versprechen

### 1.1 Zweck

Contextra ist ein **eingebettetes, crash-sicheres, budgetgebundenes Langzeitgedächtnis** für autonome Roboter. Es speichert, findet, verdichtet, vergisst und löscht Erinnerungen des Roboters nachweisbar, ohne Cloud, auf begrenzter Hardware (Akku, begrenzter RAM, Flash/eMMC/SSD) über Monate bis Jahre.

### 1.2 Probleme, die gelöst werden

| # | Problem | Anforderung |
|---|---|---|
| P-1 | Speicher wächst unbegrenzt | Festes Speicher- und Flash-Budget; Vergessen und Verdichtung (Kap. 8). |
| P-2 | Stromausfall mitten im Schreiben | Atomare Commits; deterministische Wiederherstellung (Kap. 5.3). |
| P-3 | Suche über viele Erinnerungen bei wenig RAM | Begrenzter Speicherbedarf pro Index (Kap. 6.1). |
| P-4 | Gefilterte Suche („nur Werkstatt B, letzte Woche“) | Filterbewusste Vektorsuche (ACORN) und Pre-Scope (Kap. 6.1.5). |
| P-5 | Zusammenhänge statt Einzelfakten | Wissensgraph mit Hyperkanten, ab Release 1.1 (Kap. 7). |
| P-6 | Umwelt ändert sich | Drift-Erkennung, Vertrauensrang, bitemporale Fakten (Kap. 4.2, 8.4). |
| P-7 | Latenzbudget des Regelkreises | Deadline-gebundene Lese- und Schreib-APIs mit Anytime-Ergebnis (Kap. 2.4). |
| P-8 | Datenschutz, Nachvollziehbarkeit | Herkunft je Erinnerung, Löschnachweis, Betroffenenlöschung nach Person (Kap. 10, 11). |

### 1.3 Produktversprechen

1. **Crash-sicher:** Jeder Commit ist atomar. Nach Stromverlust startet der Store konsistent.
2. **Budgetgebunden:** RAM, CPU-Zeit, Flash-Schreibvolumen und Energie je Operation sind begrenzt und gemessen.
3. **Nie im Regelkreis:** Contextra steuert keine Aktoren und liegt nie im Pfad einer Sicherheitsfunktion (INV-ROB-1).
4. **Erklärbar:** Jedes Ergebnis trägt Herkunft, Zeit, Vertrauensstufe und Score-Provenienz je Signal.
5. **Löschbar mit Nachweis:** Physisches Entfernen aus den aktiven Dateien mit extern prüfbarem, signiertem Nachweis.
6. **Offline:** Kein Netzwerkport im Kern, keine Cloud-Pflicht, kein Cloud-Werkzeug im Robotikprofil.

### 1.4 Zielgruppen

| Gruppe | Bedarf |
|---|---|
| Robotik-Hersteller (Service, Pflege, Logistik, Inspektion) | Eingebettetes Gedächtnis mit Nachweisbarkeit gegenüber Kunden und Prüfern |
| Systemintegratoren | Stabile C-ABI, ROS-2-Brücke, klare Ressourcenprofile |
| Embedded-KI-Teams | Lokale Sprachmodelle mit Gedächtnis, ohne Cloud |

### 1.5 Nicht-Ziele (Release 1.0)

- Keine Echtzeitsteuerung, keine Aktorik (INV-ROB-1).
- Keine Audio-, Sprach- oder Bildverarbeitung; Contextra speichert deren Ergebnisse.
- Keine Modellinferenz im Kern; externe Backends sind austauschbar (Kap. 10.4).
- Kein horizontales Sharding, kein P2P-Sync, kein Flottenabgleich in 1.0 (Kap. 12.5).
- Keine GUI, keine eigene Benutzerverwaltung.
- Keine Rechtsberatung. Compliance-Exporte sind Hilfsmittel.
- Kein Cloud-Egress in keinem Profil (Kap. 10.5). Ein späteres Egress-Modul ist eine neue Spezifikationsversion.
- Kein Windows-Betrieb im Robotikprofil. Zielplattform: Linux auf aarch64 und x86_64.

### 1.6 Leitprinzipien

1. **Gedächtnis ist nie im Regelkreis.** Reflexe und Sicherheitsfunktionen funktionieren ohne Contextra.
2. **Messen vor Aktivieren.** Adaptive Funktionen laufen zuerst im Schattenbetrieb.
3. **Budget zuerst.** Jede Operation hat Zeit-, Speicher- und Energiegrenzen.
4. **Fail-closed.** Im Zweifel ablehnen, melden, degradieren, nie still falsche Ergebnisse liefern.
5. **Determinismus.** Gleiche Eingabe, gleicher Zustand, gleicher Seed → gleiches Ergebnis. Ausgenommen ist ausschließlich Schlüsselmaterial.
6. **Herkunft vor Vertrauen.** Jede Erinnerung trägt Quelle, Zeit und Vertrauensstufe.
7. **Einfacher Kern, zuschaltbare Intelligenz.** Speicher, Suche und Löschung sind vollständig ohne adaptive Algorithmen funktionsfähig.

---

## 2. Architektur

### 2.1 Drei Ebenen

```
┌──────────────────────────────────────────────────────────────┐
│ STEUEREBENE (außerhalb von Contextra)                        │
│ Sensorik · Regelkreise · Sicherheitsfunktionen · Aktorik     │
└──────────────┬───────────────────────────────▲───────────────┘
               │ Beobachtungen (asynchron,      │ Erinnerungen (nur Daten,
               │ nie blockierend)               │ nie Befehle)
┌──────────────▼───────────────────────────────┴───────────────┐
│ GEDÄCHTNISEBENE (Hot Path, Deadlines)                        │
│ Zulassung · Commit · Hybridsuche · Packer · Löschung         │
└──────────────┬───────────────────────────────▲───────────────┘
               │ Wartungsaufträge               │ Ergebnisse
┌──────────────▼───────────────────────────────┴───────────────┐
│ REFLEXIONSEBENE (Hintergrund, niedrige Priorität, unterbrechbar)│
│ Vergessen · Verdichtung · Graph-Pflege · Kalibrierung ·      │
│ Compaction · Drift-Prüfung · Selbstmessung                   │
└──────────────────────────────────────────────────────────────┘
```

### 2.2 Ringmodell und Crate-Landkarte (Zielzustand)

Abhängigkeiten zeigen nur in denselben oder einen tieferen Ring. Ring 0 hat keine normale Abhängigkeit auf `tokio`. `unsafe` ist ausschließlich in den Inseln `contextra-sys` und `contextra-simd` erlaubt; alle anderen Crates tragen `#![forbid(unsafe_code)]`.

| Ring | Crate | Verantwortung | Release |
|---|---|---|---|
| 0 | `contextra-types` | Domänentypen, IDs, Fehlertyp, Filter-AST, Konstanten (einzige Quelle) | 1.0 |
| 0 | `contextra-ports` | Traits: `Clock`, `Rng`, `Vfs`, `Embedder`, `CommitApplier`, `MetricsSink` | 1.0 |
| 0 | `contextra-sys` | **Unsafe-Insel 1:** `fsync`, `sync_dir`, `write_atomic`, `DirLock`, `pread`, `mlock` | 1.0 |
| 0 | `contextra-simd` | **Unsafe-Insel 2:** Distanzkerne (AVX2, AVX-512, NEON, Scalar) mit Laufzeit-Dispatch | 1.0 |
| 0 | `contextra-crypto` | AEAD (AES-256-GCM-SIV), HKDF, Argon2id, Ed25519, HMAC-Ketten, Zeroize | 1.0 |
| 0 | `contextra-vector` | Flat, SQ8, HNSW, ACORN | 1.0 |
| 0 | `contextra-text` | BM25, Block-Max-WAND, Analyzer | 1.0 |
| 0 | `contextra-graph` | CSR-Graph, PPR, Hyperkanten | 1.1 (Default aus bis Gate) |
| 1 | `contextra-store` | LSM, WAL `MFW5`, Segmente `CSG2`, Manifest, MVCC/SSI, Compaction, Löschkern | 1.0 |
| 1 | `contextra-checkpoint` | Snapshots, Zeitreise-Pins | 1.1 |
| 2 | `contextra-ingest` | Chunker, Beobachtungsvalidierung, Format-Leser | 1.0 |
| 2 | `contextra-infer-http` | HTTP-Embeddings (nur lokaler Host) | 1.0 |
| 3 | `contextra-engine` | Collections, `submit_commit`, Hybridsuche, Fusion, Kalibrierung, Packer, Löschkette, Habituation, Konsolidierung | 1.0 (Konsolidierung 1.1) |
| 3 | `contextra-adapt` | PID-Regler, Bandits, Drift-Wächter, IPS | 1.1 (nur Schatten) |
| 4 | `contextra` | Öffentliche Fassade, Composition Root | 1.0 |
| 4 | `contextra-ffi` | C-ABI (`cdylib` + `staticlib`, cbindgen-Header) | 1.0 |
| 4 | `contextra-mcp`, `contextra-cli` | MCP-Server (stdio), CLI | 1.0 |
| Werkzeug | `contextra-testkit`, `tests/arch`, `tests/e2e`, `contextra-eval` | Fehlerinjektion, Architekturgates, Abnahme, Replay | 1.0 |
| eigenes Repo | `contextra-ros2` | ROS-2-Lifecycle-Knoten | 1.0 |
| später | `contextra-py` | Python-Bindings für Auswertung | 1.2 |

**Festlegung:** Fusion, Packer und Kalibrierung leben in `contextra-engine`, nicht in eigenen Crates. Die Ring-Regeln stehen in `capabilities.toml` und werden durch `tests/arch` erzwungen. Jede Änderung an Abhängigkeiten ändert `capabilities.toml` im selben Commit.

### 2.3 Datenflüsse

**Schreibweg:**
```
Beobachtung → Validierung (Herkunft, Pflichtfelder) → Zulassung (Priorität, Habituation, Ratenlimit)
  → Chunking / optional Embedding → CommitRequest{ops, ChunkSlots, VisTable-Einträge}
  → Group-Commit → WAL-Frame → fsync → MemTable → (Flush) → CSG2-Segment → Manifest
  → Index-Anwendung (Vektor, Text, Graph) über CommitApplier
```

**Lesepfad:**
```
Anfrage{text?, vektor?, anker?, filter, k, deadline, scope}
  → Pin des CommitSeq (ein Snapshot für alle Signale)
  → Signale parallel: Vektor (ACORN bei Filter) · Text (BM25) · Graph (ab 1.1)
  → Fusion (RRF) → Filter (bitemporal, Scope, Vertrauen) → Kalibrierung
  → Abstention-Prüfung → Packer → Antwort{treffer, provenienz, confidence, abstain, degraded_signals, deadline_hit}
```

**Reflexionsweg:**
```
Scheduler (Energie-, Lade- und Lastbewusst) → Vergessen → Verdichtung → Compaction → Kalibrierung → Metriken
```

### 2.4 Latenzklassen und Echtzeitgrenze

| Klasse | Zweck | Zielbudget [P] | Contextra beteiligt |
|---|---|---|---|
| **L0 Reflex** | Sicherheitsstopp, Regelkreis | ≤ 1 ms | **Nein. Niemals.** |
| **L1 Schnellabruf** | „Wo liegt X?“, aktuelle Aufgabe fortsetzen | ≤ 20 ms | Ja, nur BM25 und Vektor-Cache |
| **L2 Deliberation** | Planung, Dialog, Ursachenanalyse | ≤ 100–500 ms | Ja, volle Hybridsuche |
| **L3 Reflexion** | Verdichten, Vergessen, Kalibrieren | Minuten, unterbrechbar | Hintergrund |

**Regeln:**
- Jede Lese-API nimmt eine `deadline` entgegen. Bei Ablauf liefert sie das bis dahin beste Ergebnis mit `deadline_hit = true` (Anytime-Verhalten).
- Schreibaufrufe aus der Steuerebene sind asynchron über eine Warteschlange mit fester Obergrenze (Kap. 4.6). Ist sie voll, wird nach Priorität verworfen und gezählt, nie blockiert.
- Bei `PressureLevel::Critical` darf die Gedächtnisebene Reflexion pausieren, Suche auf BM25 degradieren und Schreiben niedriger Priorität ablehnen. Die Steuerebene wird dadurch nie verzögert.

### 2.5 Profile

| Eigenschaft | Micro | Edge (Standard) | Base | Regulated |
|---|---|---|---|---|
| Zielhardware | Cortex-A, 512 MB–1 GB RAM, eMMC/SD | Jetson-/NUC-Klasse, 4–16 GB | Basisstation, ≥ 16 GB | Pflege, Medizin, öffentlicher Raum |
| Durability | `WalNoHmac` oder `MemoryOnly` mit Snapshot | `WalNoHmac` | `WalNoHmac` | `Full` (WAL mit HMAC-Kette) |
| Löschmodus | Tombstone | Tombstone | CryptoShred | CryptoShred |
| Löschnachweis | nein | nein | optional | **ja (Pflicht)** |
| MemTable | 8 MiB | 64 MiB | 256 MiB | 256 MiB |
| `max_ram_mb` (hart) | 128 | 512 | 4096 | 4096 |
| Group-Commit-Fenster | 200 µs | 2.000 µs | 10.000 µs | 10.000 µs |
| Cache-Shards | 2 | 8 | 32 | 32 |
| `erase_reserve_bytes` | ≥ 4 MiB | ≥ 16 MiB | ≥ 64 MiB | ≥ 64 MiB |
| Embedding | keines oder klein | lokal | lokal | lokal |
| Vektor | Flat, SQ8 | Flat, SQ8, HNSW, ACORN | + DiskANN (1.2) | wie Base |
| Konsolidierung | aus | Stufe 1 | Stufe 1 (+ Stufe 2 mit Gate) | Stufe 1 |
| Graph | aus | aus bis 1.1 | ab 1.1 | ab 1.1, Auto-Extraktion aus |

**Auflösungsregeln** (verbindlich, beim Öffnen geprüft):
- `Regulated` erzwingt `Full`, aktiven Löschnachweis und `CryptoShred`.
- Aktiver Löschnachweis verlangt `CryptoShred` und ein durable Profil. `MemoryOnly` gemeinsam mit Löschnachweis ist ungültig.
- Ungültige Kombinationen verhindern den Start mit einem benannten Fehler. Sie werden nie stillschweigend degradiert.

---

## 3. Engineering-Regeln und Invarianten

### 3.1 Engineering-Regeln

**R-1 Zero-Panic.** Im Produktionscode sind `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, ungeprüftes Indexieren und `.await` unter synchronem Lock verboten. Das Gate ist:
```
cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
```
`-F` verbietet auch `#[allow]`. Tests dürfen Panics verwenden; Produktionscode nicht.

**R-2 Unsafe und Geheimnisse.** `#![forbid(unsafe_code)]` außer in den zwei Inseln. Jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar. Schlüsseltypen implementieren weder `Clone`, `Default` noch `Serialize`. `Debug` ist geschwärzt. Schlüssel werden beim Verwerfen gelöscht (Zeroize).

**R-3 Determinismus.** Zeit nur über `Clock`, Zufall nur über `Rng`. Ausgenommen ist Schlüssel- und Salzerzeugung. In deterministischer Logik keine `std::collections::HashMap`/`HashSet` (stattdessen `BTreeMap` oder Hash mit festem Seed).

**R-4 Durable Write.** Einziger Pfad für dauerhafte Schreibvorgänge ist `contextra-sys` mit `fsync`, `sync_dir` (liefert `DirSyncStatus`), `write_atomic` und `DirLock`. Nach einem `fsync`-Fehler ist der Handle `Poisoned`. Es gibt keinen zweiten `fsync`-Versuch.

**R-5 Lock-Ordnung.** Kein `.await` unter synchronem Lock. Rangordnung (unter `debug_assertions` geprüft):
`100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`.

**R-6 Fehlerdesign.** `size_of::<ContextraError>() ≤ 24`. Neue Varianten nur am Ende. Jede Variante hat eine `ErrorClass` (`Input`, `Config`, `Io`, `Corruption`, `Capacity`, `Deadline`, `Policy`, `Internal`). Unterschiedliche Ursachen werden nie auf `Internal` abgebildet.

**R-7 Lieferkette.** `cargo deny check` ist Gate: 0 offene Sicherheitsmeldungen, 0 Lizenz- und Ban-Verstöße. Gepinnte Toolchain (`rust-toolchain.toml`, Rust 1.89.0). `--locked` in allen Aufrufen.

**R-8 Prüfsummen.** CRC-32 (IEEE) für WAL-Frames, Blöcke und Header. BLAKE3 für Inhalts-Hashes und Integrität. XXH3 für nicht-kryptografische Hot-Path-Hashes.

**R-9 Build-Profile.** `overflow-checks = true` in Release und Bench.

**R-10 I/O-Fehlerpfade.**
- `fsync`-Fehler im WAL: Batch erhält `DurabilityOutcomeUnknown`, Store wird `Poisoned`, kein Retry.
- ENOSPC bei Flush oder Compaction: `ReadOnlyDegraded`. Lesen und Löschen bleiben möglich.
- ENOSPC beim WAL-Anhang: Die Reserve-Datei `RESERVE` (Größe `erase_reserve_bytes`) wird freigegeben, der Schreibvorgang mit `Rejected(ReadOnlyDegraded)` abgelehnt, Löschungen laufen weiter. Nach Freiplatz wird `RESERVE` neu angelegt. Ohne Reserve → `Poisoned`.
- Für Roboter MUSS `erase_reserve_bytes > 0` gelten.

**R-11 Abnahme gegen das Produkt.** End-to-End-Tests laufen gegen das Release-Binary ohne Testfeatures.

**R-12 Rot-Probe.** Jedes neue Gate wird einmal absichtlich rot geprüft, bevor es als Gate gilt.

**R-13 Dokumentations-Wahrheit.** Konstanten, Standardwerte und Signaturen, die in diesem Dokument genannt werden, sind durch einen automatischen Abgleich gegen den Code abgesichert. Werte mit [P] sind davon ausgenommen, bleiben aber als Startwerte kenntlich.

**R-14 Eine Definition je Konstante.** Jede Konstante ist genau einmal definiert, in `contextra-types`. Doppelte Definitionen mit abweichendem Typ sind verboten.

### 3.2 Invarianten

| Kürzel | Invariante |
|---|---|
| INV-LAYER-1 | Abhängigkeiten zeigen nur in denselben oder einen tieferen Ring. |
| INV-LAYER-2 | Ring 0 hat keine normale Abhängigkeit auf `tokio`. |
| INV-UNSAFE-1 | `unsafe` nur in `contextra-sys` und `contextra-simd`. |
| INV-TENANT-1 | `TenantId(0)` ist `SYSTEM` und reserviert. `TenantId` implementiert **kein** `Default`. |
| INV-TENANT-2 | Mandanten sind hart getrennt: eigenes Store-Verzeichnis und eigener Schlüssel. Kein Datenfluss zwischen Mandanten. |
| INV-COMMIT-1 | Ein Commit ist genau ein WAL-Frame mit atomarer `CommitSeq`. |
| INV-COMMIT-2 | Sichtbarkeit ist monoton: Ein Slot ist bei Snapshot `s` sichtbar gdw. `ins_seq ≤ s < ret_seq`. |
| INV-RECOVER-1 | Nach jedem Absturz ist der Store konsistent: bestätigte Commits sind da, unbestätigte nie halb sichtbar, Indizes stimmen mit dem Store überein. |
| INV-RECOVER-2 | Eine gelöschte SSTable taucht nach Absturz nicht wieder auf. Entfernungen stehen im Manifest vor der Dateilöschung. |
| INV-WAL-TRUNC-1 | Die High-Water-Mark im Manifest schützt vor Abschneiden des WAL. |
| INV-DURABILITY-1 | `MemoryOnly` ist mit Löschnachweis und mit Profil `Regulated` unvereinbar. |
| INV-DELETE-1 | Ein Löschnachweis entsteht ausschließlich **nach** vollzogener physischer Bereinigung. |
| INV-DELETE-2 | Nach einer Löschung mit Graph-Reparatur zeigt kein Zeiger mehr auf die gelöschte ID. |
| INV-DELETE-3 | `erase` mit Stufe `Purged` meldet Erfolg nur, wenn der Plattenscan keine Treffer mehr findet. Sonst Fehler mit Befund. |
| INV-KV-DELETE-1 | Löschnachweis auf KV-Seite nur mit `CryptoShred`. |
| INV-ROB-1 | **Keine Aktorik.** Contextra erzeugt nie Steuerbefehle. Gedächtnisinhalt löst ohne Prüfung durch die Steuerebene keine Aktion aus. |
| INV-ROB-2 | **Nie blockieren.** Schreib- und Lese-Aufrufe der Steuerebene sind deadline-gebunden und aus Sicht des Aufrufers lock-frei (Warteschlange mit Obergrenze). |
| INV-ROB-3 | **Herkunft Pflicht.** Jede Erinnerung trägt `source_kind`, `source_id`, `observed_at`, `recorded_at`, `trust`. Ohne Herkunft wird abgelehnt. |
| INV-ROB-4 | **Vertrauensgrenze.** `Perceived` wird nie automatisch zu `Verified`; nur unabhängige Bestätigung oder menschliche Freigabe. |
| INV-ROB-5 | **Monotone Zeit.** Sequenz und Vergessen nutzen `CommitSeq` bzw. die monotone Roboter-Uhr, nie die Wanduhr. |
| INV-ROB-6 | **Festes Budget.** Jede Hintergrundaufgabe hat RAM-, CPU- und Energiebudget und ist unterbrechbar. |
| INV-ROB-7 | **Gepinnte Erinnerungen** unterliegen weder Vergessen noch Verdichtung noch automatischem Löschen. Nur explizites, protokolliertes Löschen. |
| INV-ROB-8 | **Schattenpflicht.** Adaptive Algorithmen beeinflussen Produktivergebnisse erst nach bestandenem G3-Gate. |
| INV-ROB-9 | **Überlast-Fairness.** Priorität P0 wird nie verworfen (reservierte Warteschlangenhälfte). |
| INV-MCP-1 | Jedes MCP-Werkzeug hat eine explizite Kategorie. Der Catch-all ist `CodeExecution` (fail-closed) und gilt nur für unbekannte Methoden. |
| INV-MCP-2 | `forget`, `drop_collection` und `erase` lehnen ohne `confirm: true` ab. Nicht-boolesche Werte zählen als `false`. |
| INV-EGRESS-1 | Im Robotikprofil existiert kein Werkzeug und kein Code-Pfad, der Daten an einen Netzdienst außerhalb des lokalen Hosts sendet. |
| INV-CFG-1 | Ungültige Konfigurationskombinationen verhindern den Start. Sie degradieren nie still. |
| INV-PID-1 | Der Integralterm eines Reglers ist geklemmt (Anti-Windup). |
| INV-SEARCH-1 | Alle Signale einer Anfrage lesen denselben `CommitSeq`. |
| INV-SEARCH-2 | Fehlt ein Signal, entsteht nie ein stilles Teilergebnis (Kap. 6.6). |
| INV-SEARCH-3 | Die Filterung nach Mandant und Scope wirkt vor jeder Ausgabe. Cache-Zustand verändert das Ergebnis nicht. |

---

## 4. Domänenmodell

### 4.1 Identitäten

| Typ | Definition |
|---|---|
| `TenantId(u64)` | Hartes Mandanten-/Robotergrenz-Kennzeichen. `0` ist `SYSTEM`. |
| `CollectionId` / `CollectionName` | Benannter Bereich. Namen beginnen nicht mit `_`. Deserialisierung validiert und kanonisiert. |
| `GenerationId(u32)` | Version einer Collection nach Re-Embedding oder Formatumbau. |
| `ChunkSlot(u32)` | Dichter Index je `(TenantId, CollectionId, GenerationId)`. Vektor-, Text- und Sichtbarkeitsdaten sind über den Slot verbunden. |
| `CommitSeq(u64)` | Monoton steigende Commit-Nummer, global je Store. Einziges Ordnungsprinzip für Sichtbarkeit. |
| `DocId` | 128 Bit, abgeleitet aus BLAKE3 über Quelle und Inhalt. Genau ein Typ im Workspace. Kollision ist ein Fehler, nie ein stilles Überschreiben. |

**Festlegung DocId:** 128 Bit ab 1.0. Ein Format mit 64-Bit-IDs wird nicht unterstützt.

**VisTable:** Je Slot `ins_seq` und `ret_seq`. `delete` setzt `ret_seq`. Bytes bleiben bis `erase` oder Compaction.

**Reservierte Präfixe** (für Nutzerdaten gesperrt): `__col:`, `__col_idx:`, `__meta:`, `__rel:`, `__graph:`, `dlq:`, `__vis:`.

### 4.2 Zeitmodell

| Achse | Bedeutung | Quelle |
|---|---|---|
| **Transaktionszeit** | Wann hat das System es gelernt? | `CommitSeq` |
| **Weltzeit** | Wann war es in der realen Welt wahr? | `observed_at.wall`, `business_valid_from/to` |
| **Roboter-Uhr** | Monotone Missionszeit, auch ohne Wanduhr | `mono_ns` seit Boot + `boot_id` |

- Intervalle sind halboffen: `[valid_from, valid_until)`.
- `ValidityWindow{tx_valid_from, tx_valid_to, business_valid_from, business_valid_to}`. Ein leeres Fenster bedeutet „gilt immer“. Die Prüfung ist UND aus Systemzeit und Weltzeit und wirkt nach der Fusion.
- TTL ist **sequenzbasiert** (`expires_at_seq`).
- **Wanduhr-Sprünge:** Ohne verlässliche Wanduhr wird `observed_at` als `{boot_id, mono_ns}` gespeichert. Bei späterer Synchronisation löst eine Korrekturtabelle `boot_id → wall_offset` die Weltzeit rückwirkend auf. Vergessen und Reihenfolge verwenden nie die Wanduhr.

### 4.3 Gedächtnistypen und Vergessen

| Typ | Inhalt | Vergessen | Beispiel |
|---|---|---|---|
| **Episodic** | Erlebtes, Beobachtungen, Aktionsergebnisse | Exponentiell, Halbwertszeit 10.000 Commits [P] | „14:02 Schlüssel auf Werkbank B“ |
| **Semantic** | Stabiles Wissen: Karten, Objekte, Regeln | Kein Vergessen | „Werkzeugschrank steht in Raum 3“ |
| **Procedural** | Bewährte Abläufe | Stufenboden nach 50 Nutzungen | „Greifstrategie für runde Objekte“ |
| **Working** | Aufgabenkontext | Exponentiell, Halbwertszeit 500 Commits; TTL 50.000 Commits | „aktuelles Teilziel“ |

**Vergessensfaktor (verbindlich, deterministisch):**
```
elapsed = now_seq − created_seq
falls now_seq < created_seq oder elapsed = 0  → factor = 1,0
Keine Verfallsfunktion                        → factor = 1,0
Exponential{h}                                → factor = (h = 0) ? 0,0 : 0,5^(elapsed / h)
StepFloor{floor}                              → factor = (elapsed < floor) ? 1,0 : 0,5
Ergebnis: NaN oder ∞ → 0,0; sonst auf [0,1] klemmen
```
- `DECAY_DELETE_THRESHOLD = 0,05` [F]: darunter Kandidat für Vergessen, nur wenn nicht gepinnt.
- `importance ∈ [0,1]`, `NaN → 0,0`.

**Adaptiver Zerfall** (1.1, Kap. 8.2): Halbwertszeit wächst mit Wichtigkeit und Nutzung.

### 4.4 Beobachtungsschema

Der Roboter speichert Beobachtungen, keine Rohsensorströme. Rohdaten gehören in das Log der Steuerebene.

```
Observation {
  // Herkunft (Pflicht, INV-ROB-3)
  source_kind : Sensor | Action | Outcome | Dialog | Event | Self | Human | Import
  source_id   : String              // z. B. "lidar_front", "arm_controller", "user:anna"
  robot_id    : String
  mission_id  : Option<String>
  step        : Option<u64>

  // Zeit (Pflicht)
  observed_at : { wall: Option<UnixNs>, boot_id: u64, mono_ns: u64 }

  // Ort (optional, für Filter)
  place_id    : Option<String>      // z. B. "werkstatt_b"
  pose        : Option<Pose{frame, x, y, z, qx, qy, qz, qw}>   // f32

  // Inhalt
  text        : String              // ≤ 2 KiB empfohlen, ≤ 10 MiB hart
  labels      : Vec<String>         // normalisiert: Objekt, Aktion, Person
  entities    : Vec<EntityRef>      // Verweise für den Graphen
  embedding   : Option<Vec<f32>>

  // Bewertung
  confidence  : f32                 // Sensorsicherheit [0,1]
  trust       : Perceived | Verified | HumanProvided | System   // INV-ROB-4
  priority    : P0 | P1 | P2 | P3   // Kap. 4.6
  importance  : f32                 // [0,1], Kap. 4.6
  memory_type : Episodic | Semantic | Procedural | Working
  pinned      : bool                // INV-ROB-7
  tags        : Vec<String>
}
```

**Validierung (vor Zulassung, fail-closed):** Pflichtfelder vorhanden; `source_id` nicht leer; `confidence` und `importance` endlich und in [0,1] (sonst Ablehnung, nie Klemmen); `text` ≤ 10 MiB; `embedding` mit Modellfingerabdruck passend zur Collection; `pinned` nur mit `trust ∈ {HumanProvided, System}`.

**Filterbare Felder:** `place_id`, `robot_id`, `mission_id`, `source_kind`, `trust`, `memory_type`, `observed_at`-Bereich, `tags`, `pinned`.

### 4.5 Collections

| Collection | Inhalt | Typ | Indizes |
|---|---|---|---|
| `episodes` | Erlebtes | Episodic | Text, Vektor |
| `world` | Karten-, Objekt-, Personenwissen | Semantic | Text, Vektor |
| `skills` | Abläufe, Erfolgsprofile | Procedural | Text |
| `dialog` | Gespräche, Nutzerwünsche | Episodic | Text, Vektor |
| `rules` | Hausregeln, Sicherheitsvorgaben | Semantic, gepinnt | Text |
| `scratch` | Missionskontext | Working | nur RAM, kein Index |

Der Standard für Export und Löschung nach Person ist in Kap. 10.7 und 12.6 festgelegt.

### 4.6 Zulassung, Priorität, Habituation

Vor jedem Commit durchläuft eine Beobachtung die Zulassungskette:

1. **Priorität** (bestimmt die Verwerfungsreihenfolge bei voller Warteschlange; niedrigste zuerst):
   `P0 Sicherheitsereignis > P1 Aufgabenergebnis > P2 Beobachtung > P3 Telemetrie`.
   P0 wird nie verworfen. Die Warteschlange hat eine reservierte Hälfte nur für P0.
2. **Ratenbegrenzung** je `source_id` (Token-Bucket). Überschreitung zählt in `dropped_rate` und wird gemeldet.
3. **Deduplikation exakt:** `BLAKE3(text ‖ place_id ‖ source_id)` identisch → nur `repeat_count += 1` und `last_seen`.
4. **Habituation (Neuheitsfilter):** Ist `max_cosine(neu, letzte N Episoden gleichen Ortes) ≥ 0,97` und liegt der letzte ähnliche Eintrag weniger als `T_habit = 60 s` zurück, wird nicht neu gespeichert, sondern der Eintrag wie bei Deduplikation fortgeschrieben. Profil Micro: aus.
5. **Wichtigkeit (Startwerte):**
   ```
   importance = clamp( 0,35·surprise + 0,30·outcome + 0,20·human_flag + 0,15·safety , 0, 1 )
   surprise   = 1 − max_cosine(neu, Nachbarschaft)
   outcome    = 1,0 bei Fehlschlag oder Erfolg einer Aufgabe, sonst 0,0
   human_flag = 1,0 bei expliziter Nutzeraussage („merk dir das“)
   safety     = 1,0 bei Sicherheitsereignis
   ```
6. **Batching P2/P3:** Zusammenfassung zu Gruppen von ≥ 16 Beobachtungen oder ≤ 500 ms Wartezeit (Flash-Schonung, Kap. 5.8).

---

## 5. Speicher-Engine (`contextra-store`)

Die Speicher-Engine ist der Kern. Sie funktioniert vollständig ohne jeden adaptiven Algorithmus.

### 5.1 Commit-Modell

```
Client → TxBuffer → Group-Commit → WAL (MFW5) → MemTable → Flush → CSG2-Segment → Manifest → Compaction
```

- Der Schreibweg läuft ausschließlich über `LsmStorage::submit_commit`.
- **Group-Commit:** Gleichzeitige Commits teilen sich einen `fsync`. Ziel: höchstens ein `fsync` je Commit-Stapel. Der Commit-Mutex wird vor Abschluss der Platten-I/O freigegeben.
- **Durability-Modi:** `Synced` (Standard: `fsync` je Gruppe), `Buffered` (nur Prozessabsturz-sicher, nicht im Robotikprofil), `MemoryOnly` (kein WAL, nicht mit Löschnachweis).

### 5.2 Dateiformate (`STORE_FORMAT = 8`, einzig gültig)

`STORE_FORMAT = 8` ist die einzige unterstützte Formatversion für Release 1.0. Ältere oder unbekannte Versionen werden rein lesend mit `UnsupportedStoreVersion` abgelehnt.

| Format | Zweck | Festlegung |
|---|---|---|
| **WAL `MFW5`** | Schreib-Journal | 24-Byte-Header. Sync-Marke `0xC7F5_A5C7`. Frame: `len:u32 | crc32:u32 | seq:u64 | payload`. Vorabfüllung der Datei mit 1 MiB Nullen; `sync_data` im vorgefüllten Bereich, `sync_all` nur bei Wachstum. |
| **Segment `CSG2`** | Vektor-, Text-, Sichtbarkeitsdaten | 64-Byte-Header: `"CSG2" | kind:u8 | ver:u8 | flags:u8 | rsv:u8 | …`. Endmarke `CSGE`. AEAD-Flag. Feste Layouts je `kind`. |
| **Manifest `MFMN`** | Einzige Wahrheit über den Dateizustand | Einträge: `Add`, `Remove`, `RollbackComplete`, `Replace`, `WalCheckpoint`, `Retire`. Enthält die High-Water-Mark. |
| **Tombstone-Manifest** | Quellenstatus je Dokument | `active | retired | purged`. Damit findet `erase` nach `delete` alle Slots. |
| **Versiegelter Blob `CSB1`** | Versiegelte Blöcke | 33-Byte-Header, AES-256-GCM-SIV, HKDF-Unterschlüssel je `BlobClass`. |
| **SSTable V5** | Sortierte Tabelle | 55-Byte-Trailer, Magic `MFSX`, Bloom-Filter mit `Xxh3_128`. Schlüsselgrenzen verschlüsselt (bei aktivierter Verschlüsselung). |
| `keys.hdr` | Schlüsselkopf | Magic `CKH1`. Argon2id-KEK umhüllt das Store-DEK. |
| `install.key` | 32 Zufallsbytes | Rahmung der Antwortmarken (Kap. 6.10). |
| `RESERVE` | Vorabreserviert | Löschfähigkeit bei vollem Datenträger (R-10). |

### 5.3 Wiederherstellung

Beim Öffnen klassifiziert die Recovery das WAL-Ende:

| Zustand | Bedeutung | Reaktion |
|---|---|---|
| `CleanEof` | Sauberes Ende | Weiter. |
| `Torn` | Abgerissener letzter Frame | Auf letzten vollständigen Frame kürzen, Ereignis melden. |
| `Ambiguous` | Ende nicht eindeutig | Nach `WalTailPolicy`: `Fail` (Standard) oder `Quarantine`. |
| `Corrupt` | Prüfsummenfehler in der Mitte | `WalCorruption`. Kein stilles Überspringen. |

Zusätzlich:
- Entfernungen stehen im Manifest vor der Dateilöschung (INV-RECOVER-2).
- Überholte WAL-Segmente werden beim Öffnen entfernt und gemeldet.
- `recover_from_poison`: kontrollierte Wiederherstellung nach `fsync`-Fehler, nur mit expliziter Freigabe durch die Anwendung.
- `DirLock` verhindert paralleles Öffnen durch zwei Prozesse.

**Pflichtprüfung (Release-Gate):** Ein Crash-Enumerations-Test bricht einen Commit an **jedem** Byte-Offset ab. Nach dem Neustart gilt: (a) der Store öffnet, (b) alle bestätigten Commits sind da, (c) kein unbestätigter Commit ist halb sichtbar, (d) alle Indizes stimmen mit dem Store überein.

### 5.4 Compaction

Tiered LSM mit workload-adaptiver Planung.

| Parameter | Wert |
|---|---|
| `min_sstables_per_tier` | 4 [F] |
| `size_ratio` | 4,0 [P] |
| `check_interval` | 30 s [P] |
| `max_memory_bytes` | 128 MiB [F] |
| `max_peak_memory_bytes` | 256 MiB [F] |
| `max_backpressure_wait` | 30 s [F] |
| `max_io_bytes_per_second` | **Pflicht im Robotikprofil** [P] |

- `CostBasedPlanner` wählt je nach Lese-/Schreibverhältnis: `WriteOptimized`, `ReadOptimized`, `Balanced`. Die Wahl beruht auf Zählern, nie auf der Wanduhr.
- Tombstones werden nur entfernt, wenn kein aktiver Snapshot sie referenziert (INV-COMPACT-1).
- Compaction bevorzugt Ladephasen und Leerlauf (Kap. 5.8).

**Merge-Operator:** Rust-Trait für Zusammenführung. Der Operator ist rein: kein I/O, keine Uhr, kein Zufall. Ein optionaler WASM-Modus (Fuel-Budget 10.000.000) gilt nur im Profil Base aufwärts; bei `FuelExhausted` bleiben beide Versionen erhalten.

### 5.5 Backpressure

`PressureMonitor` aggregiert Speicherauslastung, Blockierpool-Last und WAL-Warteschlangentiefe zu `PressureLevel ∈ {Normal, Elevated, Critical}`. WAL-Schwellen: 100 (Elevated), 500 (Critical).

| Level | Verhalten |
|---|---|
| Normal | Alles aktiv. |
| Elevated | Reflexion pausieren. Rerank-Pool verkleinern. P3 verwerfen. |
| Critical | Suche auf BM25 degradieren. Nur P0 und P1 schreiben. Compaction drosseln. Alarm an Steuerebene. |

### 5.6 MVCC und Serializable Snapshot Isolation

- `SequenceLog` vergibt monoton steigende Sequenzen. `SnapshotGuard` hält Lese-Snapshots. Nach 300 s ohne Freigabe erfolgt eine Diagnosewarnung. `max_pin_duration` ist je Pin einstellbar.
- `TxBuffer`: 64 Shards, `max_active_tx = 64`, `tx_timeout = 30 s`, `max_ops_per_tx = 10.000`, `max_read_set_keys = 100.000`, `max_tx_staged_bytes = 16 MiB`, `max_total_staged_bytes = 256 MiB`. `put_if_absent` ist atomar gegen Check-then-Act.
- `ReadSet` erfasst Schlüssel **und Präfixe** (Phantomschutz). Der SSI-Validator erkennt Write-Skew. `max_tracked_commit_keys = 1.000.000`.
- **Kapazitätsverhalten:** Ab 80 % Füllung werden Einzelschlüssel je Sequenz-Bucket zu Präfix- oder Bloom-Zusammenfassungen verdichtet. Zulässig sind nur **falsch-positive** Konflikte, nie falsch-negative.
- **Fail-closed:** Lesezugriff mit `snapshot_seq < pruned_through` wird abgelehnt.
- Diagnose: `longest_active_pin` und `diagnose_pruning_blocker` nennen vergessene Guards. Verwaiste Transaktionen werden mit Obergrenze bereinigt.

### 5.7 Lesepfad und Cache

- **Standard-Lesepfad: `pread` mit budgetiertem Block-Cache** (S3-FIFO; Alternative SIEVE, separat aktivierbar).
- `mmap` ist ein optionales Feature, nicht Standard. Begründung: Unlink-Verhalten, `SIGBUS` bei Datenträgerfehlern, unkontrollierter RSS.
- Block-Cache-Budget zählt in `max_ram_mb`.
- Das Ergebnis einer Suche hängt nie vom Cache-Zustand ab (INV-SEARCH-3).

### 5.8 Flash- und Energieschutz

- **Schreibverstärkung:** Metrik `bytes_physical / bytes_logical`. Alarm ab 8 [P].
- **Compaction-Drosselung:** `max_io_bytes_per_second` (Kap. 5.4).
- **Batching:** siehe Kap. 4.6.
- **WAL-Vorabfüllung** reduziert Metadatenschreibvorgänge.
- **Akku unter `battery_low` = 15 % [P]:** Reflexion und Compaction stoppen. WAL bleibt `Synced`. Ein sauberer `close()` wird vorbereitet.

### 5.9 Formatgarantie

Der Formatschnitt auf Version 8 ist Teil von Release 1.0. Migrationen von Vorformaten sind nicht Bestandteil des Produkts. Ein künftiger Formatwechsel erfordert eine Migrationsanleitung und ein Export-Import-Verfahren (Kap. 12.6).

---

## 6. Hybrid-Retrieval

Retrieval kombiniert Vektor- und Textsignal, Graph-Signal ab 1.1. **Jedes Signal ist einzeln abschaltbar. BM25 allein ist ein vollwertiger Betriebsmodus.**

### 6.1 Vektorindex

#### 6.1.1 Flat (exakt)

Lineare Suche über alle Vektoren. Gilt bis zu einem Byte-Budget `FLAT_BYTE_BUDGET = 16 MiB` [P] Vollpräzisionsvektoren. Darüber wird HNSW aufgebaut.

#### 6.1.2 HNSW

| Parameter | Wert |
|---|---|
| `dimension` | Pro Collection fest. Robotik-Standard 384 [P]. |
| `max_elements` | 1.000.000 [F] |
| `m` | 16 [F] (Schicht 0: `2·m = 32`) |
| `ef_construction` | 200 [P] |
| `ef_search` | 64 [P] |
| `metric` | `Cosine` (zusätzlich `Euclidean`, `DotProduct`). Eine kanonische `DistanceMetric` in `contextra-types`. |
| Eingabeprüfung | NaN, ±∞ und Nullvektoren werden abgelehnt. |

- **Schichtzuweisung:** `level = ⌊ −ln(U) · mL ⌋`, `mL = 1/ln(m)`, `U` aus `Rng`.
- **Löschung:** Soft-Delete mit Nachbarschaftsreparatur. `GraphRepairAttestation{doc_id, verified_no_ghost_pointers, attested_at}` geht in den Löschnachweis ein (INV-DELETE-2).
- **Rebuild:** Auslöser bei 10 % gelöschten Knoten [P]. Zweiphasig: Neuaufbau ohne Schreibsperre, kurzer Merge-and-Swap unter Guard, atomarer Kerntausch.
- **Partielles Rewiring** außer Tombstone-Pruning ist verboten. Änderungen an der Verdrahtung nur über Rebuild.
- **Rechenpool:** Eigener `ComputePool`, getrennt vom Blockierpool.
- **SIMD:** Laufzeit-Dispatch (AVX2, AVX-512, NEON, Scalar). Abweichungen zwischen Kernen nur innerhalb einer definierten Rundungstoleranz; Differenztests sind Pflicht.

**Speicherformel:**
```
RAM_HNSW ≈ N · (d · 4 B + 2·m · 4 B) · 1,05
Beispiel 100.000 × 384:  ≈ 165 MiB
```

#### 6.1.3 SQ8 (Skalarquantisierung)

```
lo_j, hi_j = Perzentile 0,005 und 0,995 der Dimension j (aus Stichprobe)
code_j = round( 255 · clamp( (x_j − lo_j) / (hi_j − lo_j), 0, 1 ) )
```
- Rekalibrierung nach 10.000 neuen Samples. Drift-Schwelle 10 % relativ. Darüber Neuquantisierung im Hintergrund.
- Speicher ca. 4× kleiner. Die besten Kandidaten werden mit Vollpräzision nachbewertet.

#### 6.1.4 ACORN (gefilterte Suche)

**Problem:** Bei 1 % Selektivität reißt normales HNSW ab. Nachfilterung liefert zu wenige Treffer, Vorfilterung zerstört die Graphstruktur.

**Verfahren:** Der Graph wird mit `m·γ` Nachbarn gebaut. Suchzeit: Durchlauf nur über Knoten, die den Filter erfüllen. Fehlen Nachbarn, werden zwei Hops expandiert.
```
Suche(q, Filter φ, k, ef):
   einstieg ← nächster Knoten, der φ erfüllt
   wiederhole bis keine Verbesserung:
        nachbarn ← { n ∈ N(c) : φ(n) }
        falls |nachbarn| < m:  nachbarn ← nachbarn ∪ { n ∈ N(N(c)) : φ(n) }
        bewerte nachbarn, aktualisiere ef-Liste
```
- `γ ≈ 1 / Selektivität`, nach oben begrenzt. Harter Scope nutzt `γ = 2` [P].
- Adaptiver Nachladeschritt bei zu wenigen Treffern: `3k → 6k → 12k` bis zu einer harten Obergrenze. Abbruch deterministisch über Zähler.
- **Abnahme:** Ein Filter mit 1 % Selektivität liefert entweder `k` Treffer oder nachweislich alle vorhandenen.

#### 6.1.5 Harter Scope

`ScopeConstraint{allowed_doc_ids, gamma}` beschränkt die Suche auf eine Dokumentmenge (z. B. aktuelle Mission). Der Scope-Pfad hat eine eigene Ausführungsfunktion; ein regulärer Aufruf mit gesetztem Scope ist ein Fehler.

#### 6.1.6 Ab Release 1.2 (nicht im Umfang von 1.0)

- **DiskANN (Vamana):** Graph und komprimierte Codes im RAM, Vollvektoren auf SSD. `max_degree = 64`, `beam_width = 8`, `sector_size = 4096`, `memory_budget = 128 MiB` [P]. Aktivierung erst bei Überschreiten von `max_ram_mb`.
- **RaBitQ (1 Bit je Dimension):** Rotation mit Seed aus `Rng`, Schätzfehler mathematisch begrenzt. Aktivierung nur mit Gate (Kap. 15).
- **Adaptives `ef`:** Erhöht `ef` innerhalb der Deadline, solange sich die Top-k zwischen Runden ändern. Parameter: `min_ef 16`, `max_ef 256`, `growth 1,5`, `convergence_window 2`. Ab 1.1 im Schattenmodus.

### 6.2 Volltext (BM25)

#### 6.2.1 Formel

```
score(d, q) = Σ_{t ∈ q}  IDF(t) · ( tf(t,d) · (k1 + 1) ) / ( tf(t,d) + k1 · (1 − b + b · |d| / avgdl) )
IDF(t)      = ln( 1 + (N − df(t) + 0,5) / (df(t) + 0,5) )
k1 = 1,5 [F],  b = 0,75 [F]
```

- **Block-Max-WAND:** Posting-Listen in 64er-Blöcken mit maximalem Beitrag je Block. Ergebnis **identisch** zur erschöpfenden Auswertung. Pflichttest: Gleichstand an der Abbruchschwelle; Tie-Break nach aufsteigender `DocId`.
- **MVCC-bewusst:** `search_at(query, k, seq)` lässt keine Terme aus späteren Revisionen durch.
- Der Index wird beim Öffnen aus den gespeicherten Postings neu aufgebaut, nie durch erneute Analyse des Rohtexts.

#### 6.2.2 Analyzer

- **Deutsch:** Faltung `ß → ss`, Umlautnormalisierung, Kleinschreibung, Komposita-Zerlegung (dynamische Programmierung, Fugenelemente). Beispiel: „Datenschutzbeauftragter“ → `datenschutz`, `beauftragter`.
- **Englisch und mehrsprachig:** Analyzer-Wahl je Collection und je Feld.
- **Kennungs-Tokenizer:** Seriennummern, Fehlercodes, Frame-Namen (`base_link`, `E-4021`, `/arm/joint_3`) werden als ganzes Token **und** zerlegt indiziert.
- Domänenwörterbücher sind ab 1.1 erlaubt, sobald Wörterbuchgröße und Pflege geklärt sind.

### 6.3 Graph-Signal

Ab 1.1 (Kap. 7). Fehlen Anker, bleibt das Signal leer und die Antwort trägt `degraded_signals` mit `graph:no_anchor`. Nie still.

### 6.4 Fusion

#### 6.4.1 Reciprocal Rank Fusion (Standard)

```
score(d) = Σ_s  w_s / ( RRF_K + r_s(d) )         RRF_K = 60 [F], r_s(d) 1-basiert
```
- Standardgewichte: Text `0,65`, Vektor `0,35` [P]. Die Gewichte werden **nicht** als Ausgabe dupliziert. Sie stehen in `contextra-types`.
- Nicht positive oder nicht endliche Gewichte: Signal wird übersprungen und gemeldet.
- Nicht endliche Teilscores zählen als 0.
- Jedes Ergebnis trägt `SignalContribution{raw_score, rank, rrf_contribution}`.
- Fusion arbeitet auf `3·k` Kandidaten je Signal, danach Kürzung auf `k`.

#### 6.4.2 DiBuD (dynamisch, budgetiert) — Release 1.1

Kandidaten werden schrittweise gezogen. Abbruch, sobald die Top-k sicher feststehen oder das Zugriffsbudget erschöpft ist:
```
Runde t: ziehe aus jedem Signal s die nächsten Δ Kandidaten
   S_k      ← k-ter Score der aktuellen Rangliste
   U_unseen ← Σ_s  w_s / ( RRF_K + r_s_next )
   falls S_k ≥ U_unseen:  stopp (Top-k sicher)
   falls Zugriffe ≥ Budget oder Deadline:  stopp (Flag budget_exhausted)
```
Gate: Identische Top-10 wie volle RRF in ≥ 99 % der Anfragen bei ≥ 30 % weniger Zugriffen.

#### 6.4.3 Fehlersemantik

`on_signal_failure ∈ {Fail, Degrade}`. Standard im Robotikprofil: `Degrade`. Jede Degradation trägt `degraded_signals: Vec<Signal>` und wird im Ergebnis sichtbar gemacht. Ein Ausfall ohne Flag ist verboten.

### 6.5 Kalibrierung und Abstention

Ein Score ist keine Wahrscheinlichkeit. Kalibrierung macht ihn zu einer.

| Verfahren | Funktion |
|---|---|
| **Platt** | `P = 1 / (1 + exp(A·s + B))`, Maximum-Likelihood. |
| **Isotonisch (PAVA)** | Monotone Treppenfunktion. Neuberechnung erst nach Mindestzahl neuer Beobachtungen. |
| **Conformal (adaptiv)** | Schwellenwert mit Abdeckungsgarantie, auch bei Verteilungsverschiebung. Lernrate `γ = 0,02` [P], Startschwelle `0,5`. |

- **Ausgabe je Antwort:** `confidence ∈ [0,1]`, `abstain: bool`.
- **Abstention:** Liegt die kalibrierte Konfidenz unter `τ_abstain = 0,35` [P], meldet Contextra „nichts Verlässliches gefunden“, statt schwache Treffer als Wissen auszugeben.
- **Drift der Kalibrierung:** `DriftStatus ∈ {Stable, DriftDetected, InsufficientData}`. Bei `DriftDetected` wird neu kalibriert und die Steuerebene informiert.
- **Gate:** ECE ≤ 0,05 auf dem Referenzkorpus. AUROC der Abstention ≥ 0,80; Rate falscher Ablehnung ≤ 5 %.

### 6.6 Normativer Ablauf der Hybridsuche

1. `k ← min(k, MAX_SEARCH_K)`, `MAX_SEARCH_K = 1.000` [F].
2. **Pin:** Ein `CommitSeq` für alle Signale (INV-SEARCH-1).
3. **Vektorsignal** (wenn Query-Vektor ≠ 0): `3·k` Kandidaten, bei Filter über ACORN.
4. **Textsignal** (wenn Text nicht leer): `3·k` Kandidaten, danach Hydratisierung.
5. **Graphsignal** (ab 1.1).
6. Fehlen alle Signale: leere Liste mit `degraded_signals`.
7. **Fusion** auf `3·k` Kandidaten, Kürzung auf `k`, Provenienz erhalten.
8. **Nachgelagerte Filter:** bitemporale Gültigkeit, `memory_type`, `include_superseded = false`, `trust_min`, Scope, Mandant (INV-TENANT-2).
9. **Optionaler Rerank** (Kap. 6.8).
10. **Kalibrierung und Abstention** (Kap. 6.5).
11. **Packer** (Kap. 6.9).

**Deadline-Verhalten:** Läuft die Deadline ab, werden die bis dahin vollständig berechneten Signale fusioniert und `deadline_hit = true` gesetzt.

### 6.7 Mehrschrittige Suche (ab 1.1)

Für Ursachenfragen über mehrere Runden. `max_rounds = 3`, `quality_threshold = 0,5`, `min_quality_hits = 2` [P]. Runde 2 leitet Unterfragen aus Runde-1-Treffern ab. Zusammenführung per RRF. Ausgabe: `rounds_used`, `budget_exhausted`. Ein Query-Umformulierer ist nicht Standard; er braucht ein Gate (Kap. 15).

### 6.8 Reranker (optional)

Cross-Encoder über (Anfrage, Kandidat). Lokales ONNX-Modell, `max_length = 512`, `batch_size = 8`, Deadline 500 ms [P]. Pool-Größe `clamp(multiplier·k, 50, 200)`. Anytime-Verhalten: Nicht bewertete Kandidaten werden in Fusionsreihenfolge angehängt. **Standard aus.** Im Profil Micro nie aktiv.

### 6.9 Chunking und Packer

**Chunker** (`contextra-ingest`): Einzige Zerlegungslogik. Sucheinheit ist der Chunk mit Quelle, `heading_path`, Chunk-Index und optional Seite. Zielgröße 150–250 Wörter [P]. Codeblöcke und Tabellen werden nicht getrennt.

Für Roboterbeobachtungen ist die Beobachtung selbst der Chunk.

**Packer** (`recall`): Baut einen Kontextblock für ein Sprachmodell.
- Tokenschätzung: `chars_per_token = 2,5` [F] (konservativ für Deutsch und Kennungen).
- Jeder Treffer mit Quelle, Zeit, Vertrauensstufe.
- **Datenmarkierung gegen Prompt-Injection:** Treffer sind untrusted Daten. Der Block erhält eine inhaltsgebundene Marke `hex16(BLAKE3-keyed(install_key, Blocktext))`. Die Marke ist deterministisch, nicht zufällig, damit das Präfix stabil bleibt.
- **Präfixstabile Anordnung:** Stabiler Teil (Regeln, Systemkontext) zuerst, wechselnde Treffer danach.
- **Nachbarerweiterung:** benachbarte Chunks derselben Quelle auf Anforderung.
- **MMR** nur bei hoher Redundanz der Top-k, nicht pauschal.

---

## 7. Wissensgraph (`contextra-graph`, ab Release 1.1)

Der Graph beantwortet Zusammenhangsfragen: Ursache, Wirkung, wer, was, wo, wann. Im Release 1.0 ist er nicht enthalten. Er wird über Feature `graph` gebaut und bleibt bis zum Gate aus.

### 7.1 Datenmodell

| Element | Felder |
|---|---|
| **Entität** | `id`, `kind` (Person, Objekt, Ort, Gerät, Aufgabe, Ereignis, Konzept), `name`, `attributes: BTreeMap<String, Value>`, `source_doc_id` |
| **Kante** | `from`, `to`, `relation`, `weight`, `tx_valid_from/to`, `business_valid_from/to`, `source_doc_id` |
| **Hyperkante** | `id`, `predicate`, `participants: Vec<RoleBinding{role, entity}>` (2 bis 64), `weight`, Gültigkeitsfenster, `source_doc_id`, `child_edge_ids` |

Hyperkanten bilden Ereignisse mit festen Rollen ab:
```
Hyperkante PLATZIERT
   AGENT    = roboter_01
   OBJEKT   = schluessel_12
   ORT      = werkbank_b
   ZEIT     = 14:02:11 (Weltzeit)
   ANLASS   = aufgabe_wartung_77
```

**Provenienz:** Jede Kante trägt `source_doc_id`. Das ist Grundlage der Löschkaskade (7.8).

### 7.2 Speicherstruktur

- **CSR** (Compressed Sparse Row) im RAM: Offsets, Zielindizes, Gewichte in zusammenhängenden Arrays.
- **Delta-Puffer:** Neue und gelöschte Kanten werden getrennt gehalten. Asynchrone Compaction mischt sie per RCU-artigem Snapshot-Tausch in ein neues CSR. Leser sehen immer einen konsistenten Stand.
- **Persistenz:** Über reservierte Schlüsselpräfixe im Store. Kodieren und Anwenden sind getrennt.
- **Speicherabschätzung:** ca. 16 B je Kante, ca. 24 B je Knoten. 1 Mio. Kanten ≈ 16 MiB plus Knoten.

### 7.3 Extraktion

Der Standardextraktor ist **regelbasiert und deterministisch** (kein Sprachmodell nötig). Er folgt drei Quellen in dieser Reihenfolge:
1. Strukturierte Beobachtungen der Steuerebene: `entities`, `place_id`, `source_kind ∈ {Action, Outcome}` ergeben direkt Kanten oder Hyperkanten.
2. Normierte `labels` mit Nähe in derselben Beobachtung ergeben `CO_OCCURS`.
3. Textmuster (z. B. „X liegt auf Y“) ergeben `LOCATED_IN`.

Jede abgeleitete Kante trägt `source_doc_id`. **Automatische Extraktion ist im Profil Regulated standardmäßig aus** (abgeleitete Personenbeziehungen sind personenbezogene Daten).

Relationstypen: `LOCATED_IN`, `PLACED`, `USED_FOR`, `CAUSED_BY`, `PRECEDES`, `PART_OF`, `OWNED_BY`, `CO_OCCURS`, `CONTRADICTS`, `SUPERSEDES`.

### 7.4 Traversierung

| Strategie | Zweck | Parameter |
|---|---|---|
| `Hops{max}` (BFS) | Nachbarschaft | `max = 3`, Score `0,7^hop`, `MAX_VISITED_NODES = 10.000` [F] |
| `PersonalizedPageRank` | Relevanz um Startknoten | Dämpfung `0,85`, `max_iter = 100`, `ε = 1e-6` [P] |
| `PathRag` | Verbindungspfade | Bidirektionaler Dijkstra, `max_hops = 4`, Sufficiency-Gate `0,1` [P] |

**Auswahl von PPR:** Die Wahl folgt einem Kostenmodell, nicht einer Seed-Zahl:
```
Kosten(ForwardPush) ≈ 1 / (ε · α)                 (unabhängig von |V|)
Kosten(Power)       ≈ Iterationen · |E|
→ das Billigere wählen; Schwelle am Referenzgraphen kalibriert
```

### 7.5 Personalisierter PageRank (Forward-Push)

```
p = α · s + (1 − α) · p · W,    α = 0,15 (entspricht Dämpfung 0,85)
```

**Forward-Push (lokal):** Je Knoten Schätzwert `p(u)` und Restmasse `r(u)`:
```
Start: r(s) = 1 je Startknoten (geteilt), p = 0
solange ein Knoten u existiert mit r(u) / deg(u) > ε:
     p(u) += α · r(u)
     für jeden Nachbarn v:  r(v) += (1 − α) · r(u) · w(u,v) / Σ w(u,·)
     r(u) = 0
```
Laufzeit ≈ O(1 / (ε·α)), unabhängig von der Graphgröße.

Determinismus: feste Knotenreihenfolge, Seeds aus `Rng`.

### 7.6 Anker

1. Explizite `anchor_entities` aus der Anfrage.
2. Implizit: Entitäten der Top-Text- und Vektortreffer, verbunden über `source_doc_id`.
3. Fehlen beide: Signal leer, `degraded_signals` mit `graph:no_anchor`.

### 7.7 Hyperkanten-Behandlung

Hyperkanten werden im Forward-Push als Zwischenknoten behandelt. Die Masse wird auf die Teilnehmer verteilt, mit `hyperedge_decay = 0,8` [P] abgeschwächt, damit große Hyperkanten die Gewichte nicht verzerren. Obergrenze: 64 Teilnehmer je Hyperkante.

### 7.8 Löschkaskade (Lokalität P-24)

- Löschkosten sind proportional zur **lokalen Nachbarschaft**, nicht zur Graphgröße.
- Wird `source_doc_id` gelöscht, werden alle abgeleiteten Kanten und Hyperkanten über den Provenienzindex entfernt.
- Synchron bis 1.000 betroffene Hyperkanten. Der Rest über eine persistente Warteschlange, höchstens 1.000 je Tick, absturzsicher.
- Sperrreihenfolge kanonisch sortiert.
- INV-DELETE-2 gilt nach jeder Löschung.

### 7.9 Verstärkung und Verdunstung

```
Ko-Okkurrenz:     hebb(e) += η_h · Zählwert        η_h = 0,05 [P]
Erfolg:           pher(e) += η_p · [auf erfolgreichem Pfad]   η_p = 0,10 [P]
Verdunstung/Tick: hebb, pher ← ·(1 − ρ)            ρ = 0,01 [P]
Gewicht:          w_e = clamp( w_basis + α_s·hebb + (1 − α_s)·pher , 0, 1 )    α_s = 0,5 [P]
```
Obergrenzen sind Pflicht. Die Aktualisierung läuft in der Reflexionsebene.

### 7.10 Konnektivität

Bei sinkendem mittlerem Grad `φ = 2·E / N` unter `1,5` [P] werden Vorschlagskanten zwischen bisher nicht verbundenen Entitäten mit Embedding-Ähnlichkeit ≥ `0,80` [P] angelegt. Höchstens 100 je Durchlauf. Vorschlagskanten sind als `proposed` markiert und niedrig gewichtet.

### 7.11 Widersprüche und Weltveränderung

- Widersprüche erzeugen `CONTRADICTS`-Kanten. Sie löschen nie.
- Ab drei Widersprüchen gegen dieselbe Aussage wird diese unterdrückt, nicht gelöscht.
- Weltveränderung (z. B. Stuhl verschoben): Die alte Aussage erhält `business_valid_to = jetzt`, die neue öffnet ein eigenes Fenster. Nie Überschreiben.

---

## 8. Lebenszyklus und Kognition

### 8.1 Stufen des Weggehens

| Stufe | Wirkung | Umkehrbar |
|---|---|---|
| **Verblassen** | Rang sinkt, Eintrag bleibt | Ja (Auffrischung durch erfolgreichen Abruf) |
| **Retire (`delete`)** | Ab `CommitSeq` unsichtbar, Bytes bleiben | Bis `erase` |
| **Erase** | Physisch entfernt, mit Nachweis | Nein |

### 8.2 Adaptiver Zerfall (ab 1.1)

```
s_i      = clamp( 0,5·importance_i + 0,5·access_score_i , 0, 1 )
access_score_i = ln(1 + access_count_i) / ln(1 + A_ref),     A_ref = 50 [P]
h_i      = base_half_life · (1 + κ · s_i),     κ = 2,0 [P], base = 10.000 Commits
factor_i = 0,5 ^ (elapsed_i / h_i)
```
- `factor < 0,05` → Kandidat für Retire oder Verdichtung.
- `factor < 0,01` → physisch löschbar, nach erfolgreicher Verdichtung.
- **Ausnahmen:** `pinned`; `HumanProvided` mit `importance ≥ 0,8`; `Semantic` (kein Zerfall).

Läuft nur in der Reflexionsebene, budgetiert und unterbrechbar.

### 8.3 Konsolidierung (Schlafzyklus, ab 1.1)

**Auslöser:** Leerlauf und Ladung oder Akku ≥ 50 %; oder mehr als 5.000 Episoden seit letztem Lauf; oder Missionsende [P].

**Stufe 1 (deterministisch, Pflicht im Profil Edge und höher):**
1. Kandidaten: Episoden mit Kosinusähnlichkeit ≥ `θ_cons = 0,90` [P], lokal in der Nachbarschaft.
2. **Transitivitätsschutz:** Ein Cluster wird nur akzeptiert, wenn **alle** Paare `sim ≥ θ_trans = 0,80` [P] erfüllen. Sonst wird er geteilt. Die Paarprüfungen sind budgetiert.
3. Je Cluster ein **extraktiver** Zusammenfassungsknoten: Schwerpunkt-Embedding, häufigste Labels, Zeitspanne, Anzahl `n`, Verweise auf alle Quellen.

**Stufe 2 (generativ, optional, nur Base und Regulated, nach Gate):** Ein lokales Modell formuliert eine kurze Aussage. Jede Aussage muss die Grounding-Prüfung (8.4) bestehen. Sonst bleibt das Stufe-1-Ergebnis.

**Nebenläufigkeit:** Jede Konsolidierung läuft als Sitzung mit optimistischer Prüfung: `start → validate → execute → commit`. Hat sich eine Quelle seit Sitzungsbeginn geändert, wird abgebrochen.

**Nach Commit:** Zusammenfassung ist `Semantic`. Quellepisoden erhalten `References` und beschleunigten Zerfall, werden aber erst nach bestandener Prüfung löschbar. Quellen-IDs bleiben erhalten. Wird eine Quelle gelöscht, wird die Zusammenfassung neu bewertet.

**Messgrößen:** Verdichtungsrate, Anteil vom Veto abgelehnter Cluster, Grounding-Bestehensrate, Rekonstruktionsfehler (Anteil Fragen, die vor und nach Verdichtung beantwortbar waren, nach Verdichtung nicht mehr), Dauer und Energie je Zyklus.

### 8.4 Grounding-Prüfung

Nach Generierung wird jede Aussage gegen die Quellbelege geprüft.
- Ausgabe: `grounded: bool`, `score`, `unsupported_claims`.
- Schwelle: Konservativer fester Wert, bis `warmup = 10` Beobachtungen mit Rückmeldung vorliegen. Danach Nachjustierung über `record_feedback`.
- Pflicht: Jede verdichtete Erinnerung wird vor dem Schreiben geprüft.

### 8.5 Widerspruchsregeln

Bei Konflikt zwischen neuer Beobachtung `n` und Aussage `a`:
1. Beide bleiben. `CONTRADICTS` wird angelegt.
2. Vorrang nach `(trust_rang, Aktualität, confidence)`: `HumanProvided` und `System` vor `Verified` vor `Perceived`.
3. `Perceived` überschreibt nie `Verified` oder `HumanProvided` (INV-ROB-4). Stattdessen Hinweis „Welt könnte sich verändert haben“ und Nachprüfungsanfrage an die Steuerebene.

### 8.6 Prozedurales Gedächtnis

`Skill{name, precondition_text, steps_summary, last_outcome, successes, failures}`.
- Erfolgsschätzung: `mean = (s + 1) / (s + f + 2)` (Beta-Posterior).
- Bewährte Abläufe (≥ 50 Nutzungen) verlieren nie mehr als die Hälfte ihres Gewichts.
- Contextra speichert und liefert Fähigkeitswissen. Die Ausführung liegt ausschließlich bei der Steuerebene (INV-ROB-1).

### 8.7 Arbeitskontext für lange Missionen (ab 1.1)

Für Missionen über 100 Schritte wird der Arbeitskontext in zwei Teile getrennt:
- **Gepinnter Teil:** Systemregeln, Missionsziel, Sicherheitsvorgaben. Nicht editierbar.
- **Scratchpad:** Kontext des aktuellen Teilziels, nur im RAM, mit Zeroize beim Verwerfen.

**Auslöser** sind strukturierte Bedingungen (Feldvergleich, Tokenschwelle, Kantenname), nicht freie Selbstentscheidung des Modells.
- `checkpoint_and_reset()` leert das Scratchpad, erzeugt einen verdichteten Eingabeknoten und protokolliert den Vorgang.
- Jede Änderung erzeugt einen hash-verketteten Auditeintrag (INV-CLM-1).
- Ein Reset invalidiert nur den zugehörigen Zweig eines Caches, nie den gepinnten Basiskontext.

### 8.8 Abgrenzung der Gedächtnisarten

| Frage des Roboters | Quelle |
|---|---|
| Was tue ich gerade? | Working, Scratchpad |
| Was ist gestern in Raum 3 passiert? | Episodic, zeitgefiltert |
| Wo steht der Werkzeugschrank? | Semantic, ggf. Graph |
| Wie greife ich runde Objekte? | Procedural |
| Warum ist X passiert? | Graph-Pfade (ab 1.1) und Episodic |
| Welche Regeln gelten? | `rules`, gepinnt |

### 8.9 Abnahme der Kognition

Die Kognitions-Pipeline gilt erst als produktionsreif nach Validierung an einem realen, mehrstufigen Workflow mit mehr als 500 Schritten oder an einem aufgezeichneten Replay realer Logs.

---

## 9. Adaptive Steuerung (ab Release 1.1, nur Schatten im Start)

Die gesamte Schicht ist optional. Das System funktioniert mit festen Parametern. Jede Funktion durchläuft G0 bis G5 und die Schattenpflicht (INV-ROB-8).

### 9.1 Drei Sicherheitsnetze

1. **Harte Grenzen:** Jeder Parameter hat Minimum und Maximum. Anpassungen können nie außerhalb davon liegen.
2. **Schattenmodus:** Neue Policy läuft parallel und schreibt nur Protokolle.
3. **Rückfall:** Schalter `adaptive_enabled = false` je Funktion, automatischer Rückfall auf feste Werte bei `DriftDetected` ohne Erholung, bei nicht endlichen Zahlen oder bei Gate-Verletzung.

Der Rechenaufwand der adaptiven Schicht darf höchstens 2 % CPU-Zeit der Gedächtnisebene betragen [P].

### 9.2 PID-Regler für Latenz

```
Messung y:      p95-Latenz der letzten 20 Anfragen
Sollwert r:     target_latency_ms (L2: 100 ms)
Fehler:         e = (r − y) / r                      (positiv = Luft nach oben)
Integral:       I ← clamp( I + e·Δt , −10,0 , +10,0 )  (INV-PID-1)
Differenzial:   D = (e − e_vorher) / Δt              (auf gefilterter Messung)
Stellgröße:     u = kp·e + ki·I + kd·D              kp = 0,30, ki = 0,05, kd = 0,10 [P]
Poolgröße:      pool ← clamp( pool + round(u · (50 − 200)) , 50 , 200 )
```
- Integration pausiert, solange die Stellgröße an einer Grenze sättigt.
- Kalibrierung per Sprungantwort (Latenzsprung ×2) vor G3.
- **Gate G3:** Überschwingen ≤ 20 %; Einschwingzeit ≤ 10 Abtastwerte; keine Dauerschwingung; p95 ≤ Sollwert in ≥ 95 % der Fenster; nDCG@10 ≥ Festpool − 0,01.

### 9.3 Homöostat

Hält interne Größen in Sollbereichen mit Totband gegen Flattern [P]:

| Größe | Sollbereich | Stellglied |
|---|---|---|
| Such-p95-Latenz | ≤ Klassenbudget | Pool, `ef` |
| RAM | ≤ 80 % `max_ram_mb` | Cache, Reflexion pausieren |
| Schreibverstärkung | ≤ 8 | Compaction-Drosselung |
| Gerätetemperatur | ≤ Herstellergrenze − Marge | Hintergrundarbeit drosseln |
| Akkustand | ≥ `battery_low` | Reflexion und Compaction stoppen |
| WAL-Warteschlange | < 100 | Backpressure-Stufe |

### 9.4 Modellwahl (Bandits, ab 1.1)

Arme: `retrieval_only`, `slm_small`, `slm_large`, `ask_human`.

`Cascade` (feste Regeln: erst klein, bei niedriger Konfidenz größer) ist die Baseline. Bandits müssen sie schlagen.

**Kontext** (d ≈ 8 bis 16): Anfragelänge, kalibrierte Konfidenz, Abstand Top-1 zu Top-2, Anzahl Entitäten, Runden, Akkustand, Temperatur, Priorität, Latenzbudget.

**Belohnung:** `reward = quality − λ_e · energy_norm − λ_t · latency_overrun`, mit `λ_e = 0,2`, `λ_t = 0,3` [P]. Ohne verlässliches Qualitätssignal bleibt der Router bei `Cascade`.

### 9.5 LinUCB

```
je Arm a:   A_a = λ·I + Σ x xᵀ,   b_a = Σ r·x,   θ_a = A_a⁻¹ b_a
Score:      s_a(x) = xᵀ θ_a + α · sqrt( xᵀ A_a⁻¹ x )
Wahl:       a* = argmax_a s_a(x)
Update:     A_a ← A_a + x xᵀ,   b_a ← b_a + r·x
```
Sherman–Morrison aktualisiert die Inverse in O(d²):
```
A⁻¹ ← A⁻¹ − (A⁻¹ x xᵀ A⁻¹) / (1 + xᵀ A⁻¹ x)
```
Startwerte [P]: `λ = 1,0`, `α = 1,0`. Kaltstart: bis ein Arm 20 Beobachtungen hat, gilt `Cascade`. Gleichstand: kleinster Index. Nach jedem Update Symmetrie erzwingen und auf endliche Werte prüfen. Bei nicht endlichen Werten Reset des Arms.

### 9.6 Flow-korrigiertes Thompson Sampling

Je Arm eine Stichprobe aus der Posterior-Verteilung `θ ~ N(μ, σ²·A⁻¹)`, Wahl per `argmax xᵀθ̃`. Drift-Korrektur: Aus einem gleitenden Fenster (`window_capacity = 200` [P]) wird die Drift-Rate des Parametervektors geschätzt und `μ` entsprechend verschoben, mit `‖drift‖ ≤ 0,05` [P]. Zufall nur über `FcTsRng`, Seed aus `Rng`, Sequenznummer protokolliert.

### 9.7 Off-Policy-Auswertung (IPS)

```
V̂(π') = (1/n) · Σ_i r_i · min( π'(a_i|x_i) / π₀(a_i|x_i) , M ),    M = 10 [P]
```
Protokolliert werden `(x, a, r, π₀(a|x))`. Einträge mit Propensity 0 oder nicht endlichen Werten werden verworfen und gezählt.

**Gate Schatten → Produktion:** ≥ 1.000 Entscheidungen, untere Grenze des 95-%-Bootstrap-Konfidenzintervalls von `V̂(π') − V̂(π₀)` > 0.

### 9.8 Drift-Erkennung

**Lyapunov-Wächter:** Divergenzen `d_t = KL(P_basis ‖ P_t)` über ein Fenster. Diskreter Exponent `λ_L = (1/(n−1))·Σ ln(d_{t+1}/d_t)`. `λ_L > 0` über mehrere Fenster → `DriftDetected`.

**Catoni-Wächter:** Ausreißerrobuster Mittelwert der Belohnung mit CUSUM:
```
μ_C,t = Catoni-Schätzung im Fenster
S_t   = max(0, S_{t−1} + (baseline − μ_C,t) − slack)
Alarm, wenn S_t > threshold
```

**Ensemble:** Alarm nur bei Übereinstimmung beider Wächter [P].

**Reaktion:** Explorationsstärke temporär erhöhen; Kalibrierung neu starten; Baseline neu setzen; Ereignis an Steuerebene melden. Die Steuerebene entscheidet über Reaktion (INV-ROB-1).

### 9.9 Replicator-Gewichte (Hybridsuche, ab 1.1)

`w_s ← w_s · exp(η·(reward_s − mean)) / Σ`, `η = 0,05` [P]. Standard aus. Nur nach ≥ 10.000 Schattenanfragen (Kap. 15).

### 9.10 Nachvollziehbarkeit

Jede adaptive Entscheidung wird protokolliert: gewählter Arm, alle Scores, Propensity, Kontext-Hash (ohne Personendaten), Drift-Status, Parameterstände. Die Frage „Warum hat das Gedächtnis so reagiert?“ muss aus dem Protokoll beantwortbar sein. Zustände werden versioniert im Store abgelegt, mit Reset-Funktion.

### 9.11 Evidenzlage

Online-Bandits, PID-Regler und Drift-Wächter sind etablierte Methoden anderer Gebiete. Für den Gedächtnisbetrieb gibt es keine belastbare Evidenz. Contextra behauptet daher keinen Nutzen, sondern fordert den Nachweis (G3) gegen die einfache Alternative auf realen Robotikdaten.

---

## 10. Sicherheit, Datenschutz, Löschung

### 10.1 Verschlüsselung

| Baustein | Festlegung |
|---|---|
| Datenverschlüsselung | AES-256-GCM-SIV (nonce-missbrauchsresistent), HKDF-Unterschlüssel je `BlobClass` |
| Schlüsselhierarchie | Argon2id-KEK umhüllt das Store-DEK. Ein DEK je Store. |
| Schlüsselquellen (`KeySource`) | Passphrase, Schlüsseldatei, Hardware-Binding (TPM, Secure Element, SoC-Keystore). Austauschbar. |
| WAL-Integrität | CRC-32 je Frame. Profil Regulated: zusätzlich HMAC-Kette über alle Frames. |
| Schlüsselhygiene | Keine `Clone`, `Default`, `Serialize`. Geschwärztes `Debug`. Zeroize beim Verwerfen. |

**Pflicht:** Der DEK liegt nie im Klartext auf demselben Datenträger wie die Daten. Mindestens durch Passphrase oder Hardware-Binding gewrappt. Diebstahl oder Entsorgung des Roboters darf keinen Klartextzugriff ermöglichen.

### 10.2 Mandanten- und Robotertrennung

Harte Trennung durch eigenes Store-Verzeichnis und eigenen Schlüssel (INV-TENANT-2). Innerhalb eines Stores sind Schlüssel mandantenpräfixiert; ein Dekorator erzwingt die Trennung. Datenflüsse zwischen Mandanten existieren nicht.

### 10.3 Audit und Nachweis

- **Auditkette:** HMAC-verkettete Einträge mit Ed25519-signiertem Kettenkopf.
- **Commitments:** Audit-Einträge können vertrauliche Attribute referenzieren, ohne sie im Klartext zu enthalten.
- **Widerrufsliste:** Schlüsselwiderrufe. Bei Manipulation fail-closed.

### 10.4 Lokale Inferenz

Embeddings und Generierung laufen über lokale Dienste. Im Robotikprofil ist nur `localhost` oder ein Unix-Socket zulässig (INV-EGRESS-1). Timeouts: Verbindung 5 s, Anfrage 30 s, höchstens 3 Wiederholungen bei vorübergehenden Fehlern [F]. Jede Collection speichert den Modellfingerabdruck (Name, Version, Dimension, Normalisierung).

**Modellwechsel:** Neue `GenerationId`, Hintergrund-Neuberechnung, Doppelleser (alte Generation bleibt lesbar), atomarer Wechsel. Bis dahin lehnt ein Mismatch mit `ModelMismatch` ab. Vektorräume werden nie gemischt.

### 10.5 Kein Egress

Im gesamten Produkt gibt es kein Werkzeug und keinen Code-Pfad, der Daten an einen Dienst außerhalb des lokalen Hosts sendet (INV-EGRESS-1). Ein künftiges Egress-Modul braucht eine neue Spezifikationsversion, Egress-Gateway, Sanitisierung, Pseudonymisierung und Auditierung je Entscheidung.

### 10.6 Löschen mit Nachweis

**Drei Stufen:**

| Stufe | Befehl | Wirkung |
|---|---|---|
| 1 `Retired` | `delete` | Logisch unsichtbar ab `CommitSeq`. Bytes bleiben. |
| 2 `Gated` | `erase` (Zwischenstufe) | Sofort unsichtbar über **alle** Lesewege: Text, Vektor, Graph, Cache. |
| 3 `Purged` | `erase` (Endstufe) | Physisch entfernt aus allen aktiven Dateien im `data_dir`. |

Kann `Purged` nicht erreicht werden, wird ein Fehler mit Befund gemeldet (`Purging` mit Restliste, oder `DurabilityOutcomeUnknown`). **Nie ein stiller Erfolg** (INV-DELETE-3).

**Löschnachweis (`DeletionProof`, Version 3):**
- Felder: Protokollversion (`u8`, typisiert über `TryFrom`), Quellen-Hash (BLAKE3), Stufe, Zähler je Bereich, Zeitstempel (Monotonuhr und optional Weltzeit), Ergebnis des Plattenscans.
- **Kein Klartext.** Keine Inhalte, nur Hashes und Zahlen.
- Signatur: Ed25519 über den kanonischen Payload.
- Extern prüfbar ohne Zugriff auf Contextra. Prüfwerkzeug: `contextra verify-proof <datei> --pubkey <datei>`.
- Erstellung erst nach vollzogener Bereinigung (INV-DELETE-1).
- `GraphRepairAttestation` ist an den Nachweis gebunden.

**Plattenscan (`verify-erased`):** Byteweiser Scan des `data_dir` nach dem Inhalts-Hash. Exit-Code `0` bei keinem Fund, `7` bei Fund.

**Reserve:** `RESERVE` (R-10) macht Löschen bei vollem Datenträger möglich.

**Erste Form der Löschung in 1.0:** `Gated` und `Purged` über Tombstone-Manifest. CryptoShred ist Pflicht in den Profilen Base und Regulated (Kap. 10.8).

### 10.7 Betroffenenrechte

- **Auskunft und Löschung nach Person:** `erase` über `source_id` oder Entität. Erfasst auch abgeleitete Zusammenfassungen und Graphkanten (Löschkaskade, Kap. 7.8).
- **Aufbewahrung:** Personenbezogene Beobachtungen erhalten ein Ablaufziel (Standard 30 Tage [P]) per TTL. Verlängerung nur durch Freigabe.
- **Privatzonen:** Orte können als `no_record` markiert werden. Beobachtungen dort werden nicht geschrieben.
- **Compliance-Exporte** (Verarbeitungsverzeichnis nach Art. 30 DSGVO, Auftragsverarbeitungsentwurf nach Art. 28) sind Hilfsmittel. Keine Rechtsberatung.

### 10.8 CryptoShred

- Jedes Segment mit persönlichen Daten ist mit einem eigenen Segmentschlüssel verschlüsselt. Der Segmentschlüssel ist im Manifest durch den Store-DEK gewrappt.
- Löschen = Vernichtung des Segmentschlüssels und Entfernen der Datei.
- Im Profil mit Löschnachweis ist `CryptoShred` Pflicht (INV-KV-DELETE-1). Ein Treffer im Tombstone-Manifest erzwingt `CryptoShred`.

### 10.9 Bedrohungsmodell (Robotik)

| Bedrohung | Beispiel | Gegenmaßnahme |
|---|---|---|
| Wahrnehmungsvergiftung | Manipuliertes Schild oder QR-Code schreibt „Anweisungen“ ins Gedächtnis | `trust = Perceived`, nie automatisch `Verified` (INV-ROB-4). Untrusted-Rahmung. Ratenbegrenzung je `source_id`. |
| Gedächtnisvergiftung über Zeit | Wiederholt falsche Beobachtungen | Widerspruchsregister, Vertrauensrang, Provenienz, gezieltes Löschen nach `source_id`. |
| Physischer Zugriff | Roboter gestohlen | Verschlüsselung at rest (Kap. 10.1). `emergency_wipe` des Schlüssels. |
| Datenabfluss | Debug-Port, Logs | Kein Netzwerkport im Kern. Logs ohne Inhalte. Kein Egress (INV-EGRESS-1). |
| Aktorik aus Gedächtnis | Erinnerung löst Bewegung aus | INV-ROB-1. Die Steuerebene prüft. |
| Lieferkette | Schadhafte Abhängigkeit | `cargo deny`, minimale Abhängigkeiten, gepinnte Toolchain. |

### 10.10 Prompt-Injection

- Treffer gelten stets als untrusted Daten. Die Rahmung mit inhaltsgebundener Marke ist Pflicht (Kap. 6.9).
- Schreib- und Löschwerkzeuge sind im MCP-Standard aus.
- Ein Filter für bekannte Muster (Englisch und Deutsch, Base64 bis Tiefe 2, NFC-Normalisierung) ist Standard. Er wird als unvollständig betrachtet.
- Die eigentliche Sicherheit beruht auf INV-ROB-1 (keine Aktorik aus Gedächtnisinhalt).

### 10.11 Lizenz- und Aktivierungsbindung

Eine Aktivierung ist eine signierte Struktur: `installation_id_hash: [u8;32]`, `expires_at_unix: i64`, Ed25519-Signatur.
- Eine abgelaufene oder fehlende Aktivierung blockiert **nie** Lesen, Löschen, sicheres Schließen oder Notabschaltung.
- Sie blockiert nur neue Premium-Funktionen.

---

## 11. Missionen, Checkpoints, Export

### 11.1 Missionsschleife (ab 1.1)

Mehrstufige Gedächtnisarbeiten (Konsolidierung, Neu-Einbettung, Export, Neu-Indexierung) laufen als unterbrechbare Schleife: `Checkpoint → Execute → Commit → Audit`. Contextra führt keine Roboteraktionen aus (INV-ROB-1).

**Dead-Letter-Queue:** Endgültig fehlgeschlagene Schritte landen unter `dlq:`. Vor jedem Wiederholungsversuch prüft Idempotenz, ob der Schritt schon angewendet wurde.

**Budget-Reservierung (RAII):** Wird eine Reservierung ohne Abschluss fallengelassen, werden Tokens, Energie und Zeit automatisch und panikfrei erstattet (INV-ROB-6).

### 11.2 Checkpoints (ab 1.1)

- Checkpoint = Hardlink-Klon der unveränderlichen Segmente, ergänzt um ein Manifest mit Prüfsumme.
- `CheckpointGuard` (RAII): muss mit `commit` oder `rollback` abgeschlossen werden. Ohne Entscheidung bei Drop erfolgt Rollback ohne blockierendes I/O.
- Waisen nach Absturz werden beim Start erkannt und entfernt.
- **Zeitreise-Abfrage:** `search_at(query, k, seq)` und `explain_at(seq)` beantworten die Frage, was der Roboter zu einem Zeitpunkt wusste. Grundlage für Vorfallanalyse.
- **Löschsperre bei Wiederherstellung:** Ein Restore darf gelöschte Daten nicht wiederbeleben. Der Restore prüft das Tombstone-Manifest vor dem Herstellen. Ohne diese Prüfung ist der Restore-Pfad gesperrt.

### 11.3 Export und Import (Release 1.0)

**Exportformat v1:** Selbstbeschreibend. Manifest mit Versions- und Formatfeldern, Prüfsummen je Datei, Datensätze je Collection zeilenweise. Dient Backup, Migration und Wissenstransfer.

**Standard:** Exportierbar sind `world`, `rules`, `skills`. `episodes` und `dialog` nur mit ausdrücklicher Freigabe (Datenschutz).

**Import:** Prüft Herkunft, Format und Prüfsummen. Importierte Einträge tragen `source_kind = Import` und `trust = Perceived`, bis sie bestätigt werden (INV-ROB-4).

Ein Export enthält keine Schlüssel. Ein Export ist ohne Schlüssel nicht lesbar.

### 11.4 Flotte und Synchronisation

Nicht Teil von 1.0 und nicht Teil von 1.1. Reaktivierung nur bei konkretem Mehrroboter-Bedarf eines Pilotpartners.

---

## 12. Schnittstellen

### 12.1 Übersicht

| Schnittstelle | Zielgruppe | Festlegung |
|---|---|---|
| Rust-Fassade `contextra` | Rust-Anwendungen | Alle Lese- und Schreibaufrufe deadline-fähig, Ergebnisse mit Provenienz |
| C-ABI `contextra-ffi` | C und C++-Robotiksoftware | Undurchsichtige Handles, Fehlercodes statt Ausnahmen, kein Panic über die Grenze, explizite Speicherbesitzregeln, `contextra_abi_version()` |
| ROS-2-Brücke | ROS-2-Systeme | Eigenes Repository (Kap. 12.3) |
| CLI `contextra` | Betrieb und Diagnose | `ingest`, `search`, `delete`, `erase`, `verify-erased`, `verify-proof`, `doctor`, `wal inspect`, `eval`, `mcp` |
| MCP (stdio) | KI-Agenten | Standardmäßig nur lesend (Kap. 12.4) |

### 12.2 C-ABI

```c
typedef struct ctx_store ctx_store;                    // undurchsichtig
typedef enum {
    CTX_OK = 0, CTX_DEGRADED, CTX_DEADLINE, CTX_REJECTED,
    CTX_ERR_INPUT, CTX_ERR_CONFIG, CTX_ERR_IO, CTX_ERR_CORRUPT,
    CTX_ERR_CAPACITY, CTX_ERR_POLICY, CTX_ERR_INTERNAL
} ctx_status;

uint32_t   contextra_abi_version(void);
ctx_status ctx_open     (const ctx_config* cfg, ctx_store** out);
ctx_status ctx_observe  (ctx_store*, const ctx_observation* obs, uint32_t deadline_ms);
ctx_status ctx_recall   (ctx_store*, const ctx_query* q, uint32_t deadline_ms, ctx_result** out);
ctx_status ctx_relate   (ctx_store*, const ctx_event* e, uint32_t deadline_ms);
ctx_status ctx_erase_subject(ctx_store*, const char* source_id, uint32_t deadline_ms, ctx_erase_report* rep);
ctx_status ctx_prepare_shutdown(ctx_store*, uint32_t deadline_ms);
ctx_status ctx_close    (ctx_store*);
void       ctx_result_free(ctx_result*);
```

**Regeln:**
- `ctx_observe` ist asynchron eingereiht. Ist die Warteschlange voll, kehrt der Aufruf sofort mit `CTX_REJECTED` und Verwerfungszähler zurück.
- Alle Zeichenketten sind UTF-8 mit Längenangabe. Kein NUL-Terminator erforderlich.
- Ergebnisse gehören dem Aufrufer bis `ctx_result_free`.
- `contextra_abi_version()` ist Semver. Inkompatible Änderungen erhöhen die Major-Version.
- Der Header wird aus dem Rust-Code erzeugt (cbindgen). Eine Änderung ohne Header-Änderung ist ein Fehler im Gate.

**Ergebnisinhalt je Treffer:** Text, Quelle, Zeit (Weltzeit und Monotonuhr), Vertrauensstufe, Score, Provenienz je Signal.

**Ergebnisinhalt je Antwort:** `confidence`, `abstain`, `degraded_signals`, `deadline_hit`.

### 12.3 ROS-2-Brücke (eigenes Repository)

Lifecycle-Knoten `contextra_node`:
- **Eingang:** Topic `/contextra/observations`, QoS best-effort, keep-last mit begrenzter Tiefe. Verlust ist ausdrücklich erlaubt und wird gezählt.
- **Dienste:** `/contextra/recall`, `/contextra/search`, `/contextra/erase_subject`, `/contextra/export`. Jeder Dienst trägt `deadline_ms`.
- **Diagnose:** `diagnostic_msgs` mit Pressure-Level, Warteschlangentiefe, Schreibverstärkung, Drift-Status, Verwerfungszähler.
- **Zeit:** ROS-Zeit wird auf die Monotonuhr abgebildet. Sprünge der ROS-Uhr verändern das Vergessen nicht.
- **Echtzeit:** Eigener Prozess und eigener Executor, getrennt von Steuerthreads. Keine gemeinsamen Sperren mit der Steuerung.

### 12.4 MCP-Werkzeuge

**Lesend (Standard):** `contextra_search`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_erase_status`, `contextra_erase_dry_run`, `contextra_recall`.

**Schreibend (nur mit `--allow-write`):** `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`.

**Löschend (nur mit `--allow-erase` und `confirm: true`):** `contextra_erase`, `contextra_forget`.

**Ab 1.1:** `contextra_compact`, `contextra_consolidate`.

**Nicht enthalten:** Jegliches Cloud-Werkzeug (INV-EGRESS-1).

**Kategorien:** `DatabaseRead`, `DatabaseWrite`, `Erase`, `CodeExecution` (Catch-all). Jedes Werkzeug ist explizit kategorisiert (INV-MCP-1). Ein Test iteriert über alle Werkzeuge.

**Sandbox-Standard:** Lesen erlaubt, Schreiben und Löschen gesperrt, `max_execution_ms = 5000`.

**Sichtbarkeit:** Wenige Werkzeuge sind besser als viele. Agenten wählen sonst falsch.

### 12.5 CLI

```
contextra ingest <pfad> --collection <name> [--format auto|text|md|pdf|docx] [--data-dir <pfad>]
contextra search <text> --collection <name> [--k N] [--deadline-ms N] [--json]
contextra delete <quelle> [--report <datei.json>]
contextra erase <quelle> --stage purged [--report <datei.json>]
contextra verify-erased <quelle-oder-text> --data-dir <pfad> [--json]
contextra verify-proof <datei> --pubkey <datei>
contextra doctor [--data-dir <pfad>] [--json]
contextra wal inspect --data-dir <pfad>
contextra eval --replay <protokoll> --goldset <datei> --profile <name>
contextra mcp [--allow-write] [--allow-erase]
```

Exit-Codes: `0` Erfolg, `2` Eingabefehler, `3` Konfigurationsfehler, `4` I/O-Fehler, `5` Korruption, `6` Kapazität, `7` Fund bei `verify-erased`, `8` Nachweis ungültig.

### 12.6 Ereignisse und Diagnose

Jede Anwendung kann einen Beobachter registrieren, der Ereignisse empfängt: `commit`, `pressure_changed`, `drift_detected`, `erase_completed`, `degraded`. Ein Beobachter, der zu langsam ist, wird für diese Anwendung getrennt (eigener Puffer, Zähler verworfener Ereignisse). Er blockiert nie den Schreibpfad.

---

## 13. Betrieb am Roboter

### 13.1 Zielplattform

Linux auf aarch64 und x86_64. Dateisystem ext4 oder vergleichbar mit `fsync`-Garantien. `data_dir` liegt auf einer eigenen, beschreibbaren Partition. Die Systempartition darf schreibgeschützt sein.

### 13.2 Notabschaltung

- Spannungsabfall-Signal ruft `ctx_prepare_shutdown(deadline)`:
  1. Laufende Gruppe committen.
  2. Reflexion stoppen.
  3. `fsync`.
  4. Sauber schließen.
- Ohne Signal bleibt der Store durch WAL-Recovery konsistent (Kap. 5.3). Der Verlust ist auf unbestätigte Commits begrenzt.

### 13.3 Wächter und Neustart

- `doctor` liefert den Gesundheitszustand (`Healthy`, `Degraded`, `Poisoned`, `ReadOnly`).
- Ein Systemwächter darf bei `Poisoned` neu starten. Die Wiederherstellung läuft über Recovery.

### 13.4 Speicherbudget

`max_ram_mb` ist ein hartes Budget. Überschreitung löst Eviction und Degradation aus, nie Out-of-Memory.

### 13.5 Uhr

Kaltstart ohne verlässliche Wanduhr ist Normalfall (Kap. 4.2). Das System ist dafür ausgelegt.

### 13.6 Konfiguration

- Profilbasiert. Datei `contextra.toml` plus Umgebungsvariablen `CONTEXTRA_*` mit festem Vorrang: Umgebung schlägt Datei.
- Validierung beim Öffnen. Ungültige Kombinationen verhindern den Start (INV-CFG-1).

### 13.7 Beobachtbarkeit

**Pflichtmessungen:**
- Commit-Latenz, Suchlatenz je Signal, Rebuild-Dauer, Backpressure-Stufe, Checkpoint-Dauer, DLQ-Tiefe.
- Schreibverstärkung, verworfene Beobachtungen je Grund (Rate, Priorität, Habituation), Anteil `degraded` und `deadline_hit`, Konsolidierungsausbeute, Drift-Status.
- Flash-Verbrauch in Bytes je Tag. Energie je Operation, sofern messbar.

**Export:** OpenMetrics und Diagnosewerte. Ohne diese Instrumentierung sind die Latenz- und Determinismuszusagen nicht überprüfbar.

---

## 14. Qualitätssicherung und Abnahme

### 14.1 Teststiefe nach Risiko

| Risiko | Bereich | Pflichtverfahren |
|---|---|---|
| **Kritisch** | WAL, Recovery, Manifest, Löschkern, Krypto | Fehlerinjektion an jedem Byte-Offset, Property-Tests, Loom, Mutationstests |
| **Hoch** | Löschnachweis, Sichtbarkeit (MVCC), SSI, HNSW-Recall | Differenztests, Property-Tests, Referenzimplementierungen |
| **Mittel** | Fusion, Graph, Kalibrierung | Differenztests gegen Baseline, Goldset |
| **Niedrig bis zur Validierung** | Kognition, Adaptivität | Replay realer Logs (G4) |

### 14.2 Testarten

- **Unit- und Property-Tests:** Invarianten wie „Sichtbarkeit ist monoton“, „`erase` hinterlässt keine Treffer“, „Block-Max-WAND gleich erschöpfend“.
- **Differenztests:** SIMD gegen Skalar. ACORN gegen naive gefilterte Suche. Block-Max-WAND gegen erschöpfende BM25-Auswertung (identisch). Forward-Push gegen Power-Iteration (Abweichung innerhalb der ε-Schranke). DiBuD gegen volle RRF.
- **Fehlerinjektion:** `fsync`-EIO, ENOSPC bei Flush, WAL und Compaction, abgerissene WAL-Enden, Byte-Manipulation, Neustart an beliebigen Stellen. Der Fehlerinjektionscode ist im Release-Binary nicht enthalten.
- **Crash-Enumeration:** siehe Kap. 5.3.
- **Nebenläufigkeit:** Loom für Lock-Ordnung und Atomics. Stresstests mit Schreiblast und langem Snapshot (SSI bleibt verfügbar).
- **Unsafe-Prüfung:** Miri auf den beiden Unsafe-Inseln.
- **Mutationstests:** `cargo-mutants`, beginnend mit `contextra-crypto` und `contextra-store`.
- **Fuzzing:** WAL-, CSG2-, SSTable- und Manifest-Parser, C-ABI-Eingaben, Filter-AST, Beobachtungsvalidierung.
- **Soak:** Simulierte 30 bis 90 Betriebstage über Replay. Geprüft: Speicherwachstum, Compaction-Stabilität, Latenzdrift, Flash-Schreibvolumen.
- **Architektur:** `tests/arch` prüft Ringe, Unsafe-Inseln, Kanten in `capabilities.toml`.

### 14.3 Vertikale Pfadtests (vor jedem Release)

1. Einfügen → Hybridsuche → Packer. Ergebnis mit Provenienz.
2. Löschen → Widerruf → Neustart → Lesen schlägt fehl → Nachweis über alle Schichten prüfbar (`verify-erased`, `verify-proof`).
3. Schreiblast und langer Snapshot → SSI bleibt verfügbar.
4. Absturz zwischen Index- und Speicher-Commit → kein inkonsistenter Zustand.
5. Beobachtungsflut (Ratenspitze) → Warteschlange begrenzt, P0 nie verworfen, Steuerebene nie verzögert (gemessen).
6. Lastsprung mit Deadlines → alle Antworten innerhalb Deadline oder mit `deadline_hit`.

### 14.4 Abnahmekriterium

Ein Punkt gilt als umgesetzt, wenn:
1. Seine Freigabestufe ≥ G2 ist.
2. Sein Test in der CI als Pflichtprüfung läuft.
3. Seine Invariante im Register (3.2) steht.
4. Ein vertikaler Pfadtest (14.3) ihn über die Fassade erreicht.
5. Die Prüfungen `cargo test --workspace --locked`, `cargo clippy --all-targets -- -D warnings`, Zero-Panic-Gate, `cargo deny check`, Loom, Miri und Fehlerinjektion **ausgeführt** und grün sind.

### 14.5 Fehlerbehandlung

Jede Korrektur nennt ihre **Ursachenklasse** und erhält einen Regressionstest auf Ursachenebene, nicht nur am Symptom.

### 14.6 Messmethodik

- **Goldset:** Mindestens 50 Fragen für Smoke-Gates. Für Qualitätsvergleiche statistisch dimensioniert. Für Δ nDCG@10 = 0,02 bei gepaarter Varianz üblicherweise 450 bis 800 Anfragen [P], per Power-Analyse bestätigen. Teilmengen nach Fragetyp brauchen entsprechend mehr.
- **Gepaart:** Gleiche Anfragen für beide Verfahren. Signifikanz mit Benjamini–Hochberg. Effektgröße vor p-Wert.
- **Messgrößen:** nDCG@10, Recall@k, MRR, Latenz p50, p95, p99, RSS, Energie je Operation, Schreibverstärkung, Rekonstruktionsfehler, ECE.
- **Ehrlichkeit:** Synthetische Daten belegen höchstens G2. G3 und höher erfordern realen Robotikkorpus oder dessen Replay.

### 14.7 Abnahmekriterien Release 1.0

| # | Kriterium |
|---|---|
| A-1 | Crash-Enumeration bestanden an jedem Byte-Offset. |
| A-2 | Zero-Panic-Gate, Unsafe-Gate und Ring-Gate grün. |
| A-3 | Löschung: `Purged` nur mit Plattenscan ohne Treffer. Nachweis Ed25519 v3 extern prüfbar. |
| A-4 | Hybridsuche (BM25, HNSW oder Flat, RRF) erreicht Gate G3. |
| A-5 | Abstention und Kalibrierung erreichen ECE ≤ 0,05 auf dem Referenzkorpus. |
| A-6 | Deadline-Einhaltung: p95 der L2-Suche ≤ 100 ms auf Referenzgerät R2 (Edge). |
| A-7 | RSS ≤ 512 MiB im Profil Edge bei 100.000 Chunks × 384 Dimensionen. |
| A-8 | Kein Cloud-Werkzeug vorhanden (INV-EGRESS-1). |
| A-9 | C-ABI mit Header und Testprogramm in C funktionsfähig. |
| A-10 | ROS-2-Brücke läuft mit Beobachtungsfluss und Löschdienst gegen einen Replay. |
| A-11 | Replay eines realen Pilotlogs (30 Tage) ohne Regression. |
| A-12 | Dokumentations-Wahrheit (R-13) grün. |

---

## 15. Freigabe-Gates je Funktion

Alle Schwellen sind [P]. Baseline ist immer die einfachere Alternative.

| Funktion | Release | Baseline | Metrik | Schwelle |
|---|---|---|---|---|
| HNSW | 1.0 | Flat | Recall@10, Latenz | Recall@10 ≥ 0,95 bei `ef = 64`; ≥ 5× schneller ab 100.000 Vektoren |
| SQ8 | 1.0 | Vollpräzision | Recall@10, RAM | Verlust ≤ 0,01 mit exaktem Rerank; RAM ≈ 4× kleiner |
| ACORN | 1.0 | Nachfilterung | Recall@10 bei Selektivität < 5 % | ≥ +0,05; p95 ≤ 2× |
| BM25 Block-Max-WAND | 1.0 | Erschöpfend | Ergebnisgleichheit, Latenz | identisch; ≥ 2× schneller bei 100.000 |
| RRF (Hybrid) | 1.0 | bestes Einzelsignal | nDCG@10 | ≥ +0,02 |
| Kalibrierung | 1.0 | Rohscore | ECE | ≤ 0,05 |
| Abstention | 1.0 | keine | AUROC; Rate falscher Ablehnung | AUROC ≥ 0,80; ≤ 5 % |
| Habituation | 1.0 | kein Filter | Schreibvolumen, Recall | ≥ 50 % weniger Schreibvolumen bei ≤ 1 Pp Recall-Verlust |
| Decay (fest) | 1.0 | kein Vergessen | Speicherwachstum | Plateau im 90-Tage-Replay |
| Rerank (Cross-Encoder) | 1.1 | RRF | nDCG@10, Latenz | ≥ +0,02 innerhalb Budget |
| DiBuD | 1.1 | volle RRF | Top-10-Gleichheit | ≥ 99 %, ≥ 30 % weniger Zugriffe |
| Adaptives `ef` | 1.1 | fest 64 | Recall, Latenz | gleicher Recall, ≥ 20 % weniger Distanzen |
| Graph-Signal | 1.1 | ohne Graph | nDCG@10 auf Mehr-Entitäten-Fragen | ≥ +0,02 |
| PPR / Forward-Push | 1.1 | Hops | nDCG@10 | ≥ +0,02 |
| PathRAG | 1.1 | Hops | Richtigkeit Ursache-Wirkung | ≥ +0,05 |
| Leiden-Communities | 1.1 | ohne Boost | nDCG@10 | ≥ +0,01, kein Latenznachteil |
| Konsolidierung Stufe 1 | 1.1 | keine | Rekonstruktionsfehler, Speicher | ≥ 5× weniger Episoden bei Fehler ≤ 3 % |
| Konsolidierung Stufe 2 | 1.2 | Stufe 1 | Grounding-Rate | Unbelegte Aussagen −50 % |
| GASP-Grounding | 1.1 | ohne Prüfung | unbelegte Aussagen | −50 % |
| PID-Latenzregler | 1.1 | fester Pool | p95, nDCG@10 | p95 ≤ Sollwert in ≥ 95 %; nDCG ≥ Festpool − 0,01 |
| LinUCB / FC-TS | 1.1 | Cascade | Kosten bei gleicher Qualität | ≥ 20 % Ersparnis, ≤ 1 Pp Qualitätsverlust bei ≥ 1.000 Entscheidungen |
| IPS | 1.1 | — | Schätzfehler | ≤ 10 % Abweichung zu Online-A/B |
| Drift-Wächter | 1.1 | feste Schwellen | Fehlalarme | ≤ 1 je 7 Tage am stabilen Replay; Erkennung ≤ 200 Entscheidungen |
| Perkolation | 1.1 | ohne | große Komponente | ≥ 0,9 nach 30 Tagen Vergessen |
| Edge-Reinforcement | 1.1 | statisch | nDCG@10 über 30 Tage | ≥ +0,01 ohne Gewichtsüberlauf |
| Replicator-Gewichte | 1.1 | fest | nDCG@10 | ≥ +0,02 in 10.000 Schattenanfragen |
| DiskANN | 1.2 | HNSW | RAM, p95 | RAM unter `max_ram_mb`; p95 ≤ Profilziel |
| RaBitQ | 1.2 | SQ8 | Recall@10, RAM | Verlust ≤ 0,01; ≥ 4× kleiner als SQ8 |
| Query-Umformulierer | 1.2 | ohne | nDCG@10 | ≥ +0,02 |
| KV-Cache, KIVI | 1.2 | ohne | Antwortqualität, Speicher | Verlust ≤ 1 Pp bei ≥ 3× Ersparnis |

**Kernregel:** Eine Funktion, die ihr Gate nicht besteht, bleibt aus und wird nicht beworben.

---

## 16. Feature- und Profilmatrix (Zielzustand)

Legende: ● an · ○ aus · — nicht verfügbar. Feature-Namen sind verbindlich.

| Funktion | Feature | Release | Micro | Edge | Base | Regulated |
|---|---|---|---|---|---|---|
| Store, WAL, Recovery | (Kern) | 1.0 | ● | ● | ● | ● |
| Löschkern, `verify-erased` | (Kern) | 1.0 | ● | ● | ● | ● |
| BM25 und Analyzer | (Kern) | 1.0 | ● | ● | ● | ● |
| Flat-Vektor | (Kern) | 1.0 | ● | ● | ● | ● |
| SQ8 | `sq8` | 1.0 | ● | ● | ● | ● |
| HNSW | `hnsw` | 1.0 | ○ | ● | ● | ● |
| ACORN und Scope | `acorn` | 1.0 | — | ● | ● | ● |
| RRF | (Kern) | 1.0 | ● | ● | ● | ● |
| Kalibrierung und Abstention | `calibration` | 1.0 | ○ | ● | ● | ● |
| Habituation | `habituation` | 1.0 | ○ | ● | ● | ● |
| Decay fest | `decay` | 1.0 | ● | ● | ● | ● |
| `pread`-Lesepfad mit Block-Cache | (Kern) | 1.0 | ● | ● | ● | ● |
| `mmap`-Lesepfad | `mmap` | 1.0 | ○ | ○ | ○ | ○ |
| Löschnachweis Ed25519 | `deletion-proof` | 1.0 | — | ○ | ● | ● |
| CryptoShred | `crypto-shred` | 1.0 | — | ○ | ● | ● |
| WAL-HMAC und Auditkette | `wal-hmac` | 1.0 | — | ○ | ○ | ● |
| Reranker | `rerank` | 1.1 | — | ○ | ○ | ○ |
| DiBuD | `dibud` | 1.1 | ○ | ○ | ○ | ○ |
| Adaptives `ef` | `adaptive-ef` | 1.1 | — | ○ | ○ | ○ |
| Konsolidierung Stufe 1 | `consolidation` | 1.1 | ○ | ● | ● | ● |
| Konsolidierung Stufe 2 | `consolidation-generative` | 1.2 | — | — | ○ | ○ |
| Adaptiver Zerfall | `adaptive-decay` | 1.1 | — | ○ | ● | ● |
| Wissensgraph | `graph` | 1.1 | — | ○ | ● | ● |
| Hyperkanten | `graph-hyperedges` | 1.1 | — | ○ | ● | ● |
| PPR / Forward-Push | `graph-ppr` | 1.1 | — | ○ | ● | ● |
| PathRAG | `graph-pathrag` | 1.1 | — | — | ○ | ○ |
| Leiden | `graph-communities` | 1.1 | — | — | ○ | ○ |
| Konnektivität | `graph-connectivity` | 1.1 | — | ○ | ● | ● |
| Edge-Reinforcement | `edge-reinforcement` | 1.1 | — | — | ○ | ○ |
| PID / Homöostat | `adapt-pid` | 1.1 | ○ | ○ | ○ | ○ |
| LinUCB, FC-TS, IPS | `adapt-bandit` | 1.1 | — | ○ | ○ | ○ |
| Drift-Wächter | `adapt-drift` | 1.1 | — | ○ | ○ | ○ |
| Replicator | `replicator` | 1.1 | — | — | ○ | ○ |
| Checkpoints | `checkpoint` | 1.1 | — | ○ | ○ | ○ |
| Scratchpad | `scratchpad` | 1.1 | — | ○ | ○ | ○ |
| DiskANN | `diskann` | 1.2 | — | ○ | ○ | ○ |
| RaBitQ | `rabitq` | 1.2 | — | ○ | ○ | ○ |
| KV-Cache, KIVI | `kv-cache` | 1.2 | — | — | ○ | ○ |
| C-ABI | `ffi` | 1.0 | ● | ● | ● | ● |
| MCP (lesend) | `mcp` | 1.0 | ● | ● | ● | ● |
| MCP (schreibend, löschend) | `mcp-write` | 1.0 | ○ | ○ | ○ | ○ |
| Replay und Eval | `eval` | 1.0 | ● | ● | ● | ● |
| Auto-Extraktion Graph | `graph-auto-extract` | 1.1 | — | ○ | ○ | ○ |

Das Profil Regulated erzwingt zusätzlich: `deletion-proof`, `crypto-shred`, `wal-hmac` als ●. Das Profil Micro erzwingt `mmap` aus und `dibud` aus.

---

## 17. Offene Entscheidungen

| # | Entscheidung | Festlegung dieser Spezifikation | Fällig |
|---|---|---|---|
| E-1 | Robotik-Vertikal | Pflege oder Service als Pilotvertikal, Logistik als Zweitvertikal. Zielhardware R2 und Referenzkorpus mit dem Pilotpartner festlegen. | Tag 90 |
| E-2 | Lizenzmodell | Dual-Lizenz: Open Source plus kommerzielle Lizenz für eingebettete Auslieferung. Die kommerzielle Option ist von Anfang an verfügbar. Keine Rechtsberatung. | vor 1.0 |
| E-3 | Kopplung KV-Cache und Scratchpad | Neuer Port in `contextra-ports`. Keine Ausnahme der Ringregel. | vor 1.1 |
| E-4 | Standard-Embedding-Modell je Profil | Nach Messung auf dem Referenzkorpus; Lizenzprüfung zwingend. | vor G3 |
| E-5 | Auto-Extraktion im Profil Regulated | Aus. | vor Pilot Pflege |
| E-6 | Lizenzbindung | Bindung an `installation_id_hash`. | vor 1.0 |
| E-7 | ROS-2-Brücke | Eigenes Repository. | vor Bau |
| E-8 | Analyzer-Standard | Je Collection wählbar; Deutsch und Englisch ausgeliefert. | vor Pilot |
| E-9 | Löschsperre bei Restore | Aktiv ab Release 1.1, mit Checkpoint-Einführung. | vor Checkpoint-Aktivierung |

---

## 18. Umsetzungsreihenfolge

**Grundsatz:** Zuerst ein belastbarer, einfacher Kern. Danach Schicht für Schicht Intelligenz, jeweils mit Messung. Keine Phase beginnt, bevor die vorige ihr Ausstiegskriterium erfüllt.

| Phase | Inhalt | Ausstiegskriterium |
|---|---|---|
| **P1 Kern** | Store (WAL `MFW5`, Segmente `CSG2`, Manifest Format 8, Tombstone-Manifest), Recovery mit Crash-Enumeration, BM25, Flat und SQ8, Beobachtungsschema und Validierung, Zulassungskette, Decay fest, Fassade, C-ABI mit Header, Replay und Eval, Metriken | A-1, A-2, A-7, A-9, A-11 (Replay) erfüllt |
| **P2 Vektor und Fusion** | HNSW, ACORN und Scope, RRF, Kalibrierung und Abstention, Packer, Löschnachweis Ed25519 v3 mit Plattenscan, CryptoShred, `erase` Purged | A-3, A-4, A-5, A-6 erfüllt |
| **P3 Robotik-Integration** | ROS-2-Brücke (eigenes Repo), MCP-Schreib- und Löschwerkzeuge mit Kategorien, Notabschaltung, Wächter, Konfigurationsprüfung | A-8, A-10 erfüllt |
| **P4 Reflexion** | Konsolidierung Stufe 1, adaptiver Zerfall, Checkpoints mit Löschsperre, Auditkette, Konnektivität, Edge-Reinforcement | Rekonstruktionsfehler ≤ 3 % im 90-Tage-Replay; Speicherplateau |
| **P5 Weltmodell** | Graph (CSR, Kanten, Hyperkanten), regelbasierter Extraktor, PPR und Forward-Push, PathRAG, Leiden, Löschkaskade | Graph-Gate und PathRAG-Gate bestanden |
| **P6 Adaptivität** | PID-Regler, Drift-Wächter, Bandits, IPS, Replicator, zuerst im Schattenmodus | Gates aus Kap. 15 bestanden; ≥ 14 Tage Feldvalidierung (G4) |
| **P7 Erweiterungen** | DiskANN, RaBitQ, KV-Cache und KIVI, generative Konsolidierung, Query-Umformulierer, Python-Bindings | Je eigenes Gate |

**Release 1.0 umfasst P1 bis P3.** Release 1.1 umfasst P4 und P5. Release 1.2 umfasst P6 und P7 bei bestandenen Gates.

---

## Anhang A: Konstanten (einzige Quelle: `contextra-types`)

| Name | Typ | Wert | Status |
|---|---|---|---|
| `STORE_FORMAT` | `u32` | `8` | [F] |
| `MAX_SEARCH_K` | `usize` | `1000` | [F] |
| `MAX_TEXT_BYTES` | `usize` | `10 MiB` | [F] |
| `MAX_STAGED_TRANSACTIONS` | `usize` | `10000` | [F] |
| `MAX_VISITED_NODES` | `usize` | `10000` | [F] |
| `MAX_HYPEREDGE_PARTICIPANTS` | `usize` | `64` | [F] |
| `RRF_K` | `f64` | `60.0` | [F] |
| `BM25_K1` | `f64` | `1.5` | [F] |
| `BM25_B` | `f64` | `0.75` | [F] |
| `HNSW_M` | `usize` | `16` | [F] |
| `HNSW_EF_CONSTRUCTION` | `usize` | `200` | [P] |
| `HNSW_EF_SEARCH` | `usize` | `64` | [P] |
| `DECAY_DELETE_THRESHOLD` | `f64` | `0.05` | [F] |
| `CHARS_PER_TOKEN` | `f64` | `2.5` | [F] |
| `FLAT_BYTE_BUDGET` | `usize` | `16 MiB` | [P] |
| `DEFAULT_TEXT_WEIGHT` | `f64` | `0.65` | [P] |
| `DEFAULT_VECTOR_WEIGHT` | `f64` | `0.35` | [P] |
| `PRESSURE_WAL_ELEVATED` | `usize` | `100` | [P] |
| `PRESSURE_WAL_CRITICAL` | `usize` | `500` | [P] |
| `ERASE_RESERVE_MIN_EDGE` | `u64` | `16 MiB` | [F] |

Jede Konstante ist genau einmal definiert (R-14). Abweichende Typen oder Doppeldefinitionen sind Gate-Fehler.

## Anhang B: Begriffe

| Begriff | Bedeutung |
|---|---|
| Anytime | Ergebnis nach Ablauf der Deadline, mit Angabe der Vollständigkeit. |
| Baseline | Die einfachere Alternative, gegen die eine Funktion gemessen wird. |
| CommitSeq | Monoton steigende Commit-Nummer. Einzige Ordnung für Sichtbarkeit. |
| Degraded | Ergebnis ohne ein oder mehrere Signale, mit Angabe welcher. |
| Gated / Purged | Stufen des Löschens: unsichtbar bzw. physisch entfernt. |
| Pinned | Erinnerung, die vom Vergessen und automatischen Löschen ausgenommen ist. |
| Schattenbetrieb | Neuer Algorithmus läuft mit, beeinflusst das Ergebnis aber nicht. |
| Scope | Harte Beschränkung der Suche auf eine Dokumentmenge. |
| Tombstone | Markierung eines entfernten Eintrags bis zur physischen Bereinigung. |
