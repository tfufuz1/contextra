# Contextra – Master-Spezifikation (v10.1 — Unified Dual-Purpose Core)

*Stand: 2026-12-18 · Code-Basis: `HEAD 6a0c70380` · Entscheidungsregister: [`docs/ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) (Rev. 22, aktiv `D-180` bis `D-208`)*

*Neu in v10.1 (`D-208`): Konsolidierung des 8,5-h-End-to-End-Laufs (17.12.2026) und der Tiefenanalysen (`P01`–`P20`). Korrigiert die Vektor-RAM-Rechnung in §5.7 (56,5 MiB real für 100k×384d SQ8+HNSW statt 36,6 MiB), ergänzt Cross-ISA-Determinismus (`i32` + FMA-freies `f64`), ARM64-NEON-/AVX2-Batch-Kerne, segmentiertes HNSW (`calibrate_ef()`, `RECALL_EF_FLOOR = 128`), `ViewSlot`-Cutover-Isolation, atomare `CreateCollection`+`BindFingerprint`, `ErasureIoStage`, `EntityId(NonZeroU64)`, 128-B-`CachePadded`-`BlockCache`, `O_DIRECT|RWF_DSYNC`/`RWF_DONTCACHE`, `FusionMode::Convex`, kommerzielle Embedding-Lizenz-Policy (keine CC-BY-NC-Modelle), selektives `mlock`-Pinning (`≤ 512 KiB`), `PREEMPT_RT`-Jitter-Gates sowie verbindliche Benchmark-Messhygiene.*

*Historie v10.0 (`D-207`): Zielentwurf für einen neuen Speicherkern (Wert-Log als einzige Wahrheit, Schlüsselindex mit Zeigern, Superblock als einziger Publikationspunkt, Suchindizes als Cache-Dateien). Ob er gebaut wird, entscheidet die Abnahme des heutigen Kerns (§5.8).*

> **Evidenz-Legende (verbindlich in allen Dokumenten):**
> - **Verifiziert:** Kompiliert und durch echten Test-/Werkzeuglauf belegt.
> - **Statisch geprüft:** Direkt im Quelltext oder Git-Verlauf gelesen, nicht laufzeitgetestet.
> - **Soll / Ziel:** Verbindliches Zielverhalten für 1.0, 1.1 bzw. 1.2, noch nicht (vollständig) im Code umgesetzt.
> - **Ungeprüft:** Nicht auf dieser Umgebung gelaufen (z. B. Windows-/macOS-Runner, R0-/R1-/R2-Zielhardware-Benchmarks, Nightly-Loom/Miri).

> **Parameterklassen & Freigabestufen (verbindlich):**
> - **`[F]` (Festlegung):** Vertragswert; Änderung erfordert neue Spezifikationsversion.
> - **`[P]` (Startwert):** Begründet gewählt, muss vor Bestehen des Freigabegates am Referenzkorpus / Referenzgerät kalibriert werden.
> - **Freigabeleiter G0–G5:** **G0** Skelett → **G1** implementiert hinter Feature-Flag (Default aus) → **G2** Unit-/Property-/Differenz-/Fehlerinjektionstests grün → **G3** gepaarte Messung auf R0–R2 gegen einfachere Baseline gewonnen → **G4** ≥ 14 Tage Replay/Schattenbetrieb ohne Regression → **G5** Standard im Zielprofil. Keine Funktion wird Default ohne bestandenes G3-Gate.

---

## 1. Quellen und Rangfolge (`D-179`, `D-181`)

Contextra nutzt eine verbindliche **3-Schichten-Dokumentation**. Bei Widerspruch gewinnt die niedrigere Rangzahl:

1. **`docs/SPEC.md`** (diese Datei, v10.1) — einziger stabiler Architektur-, Produkt- und Engineering-Vertrag für B2B-DSGVO-RAG und Physical AI.
2. **`docs/ENTSCHEIDUNGEN.md`** — Index der Einzelentscheidungen unter `docs/entscheidungen/` (`D-180` bis `D-208`). Ältere Kennungen sind vergeben, ihr Herleitungstext ist entfernt; Nachweis in [`docs/entscheidungen/00-historische-kennungen.md`](entscheidungen/00-historische-kennungen.md).
3. **`capabilities.toml`** — Ringe, Reifegrade, Unsafe-Inseln und erlaubte Kanten (`may_depend_on`), erzwungen durch `tests/arch`.
4. **`BACKLOG.md`** in der Wurzel (Regeln, crate-übergreifende Verträge) und je Crate (`D-194`). Keine `PLAN.md`-, `HANDOFF.md`- oder Schatten-Auditdateien.
5. **Code am HEAD mit grünen Tests** sowie die automatisch generierte **`docs/WORKSPACE_MAP.md`**.
6. **Beschreibend:** `README.md` (Wurzel und je Crate), `CLAUDE.md`, `tools/README.md`.
7. **Informativ (nicht normativ):** `docs/physical-ai/` (historische Recherchen, Audit-Grundlage und Entwürfe, vollständig in diese SPEC überführt), `docs/research/` (Index [`docs/research/INDEX.md`](research/INDEX.md)), `evidence/`.

Generierte Detailberichte (Interface-Spezifikation, Coupling-Report) werden **nicht** eingecheckt, sondern nach `target/reports/` oder in das git-ignorierte `docs/kontext/` geschrieben (`D-119`; `python3 tools/ctx.py doku`).

---

## 2. Produktauftrag, Dual-Purpose-Architektur und Profile (`D-171`, `D-180`, `D-192`, `D-195`, `D-200`)

### 2.1 Mission und Produktversprechen

Contextra ist eine **eingebettete, crash-sichere, budgetgebundene Wissens-, Retrieval- und Langzeitgedächtnis-Engine in Rust** für zwei gleichrangige Einsatzwelten auf genau einem gehärteten Speicherkern:
1. **Lokales DSGVO-RAG (B2B-OEM, Kanzleien, Kliniken, Mittelstand):** Deutsche und mehrsprachige Volltextsuche (BM25/WAND), optionale Vektorsuche, verifizierbare physische Löschung (`Purged`), Subject-DEK-`CryptoShred` und extern prüfbare Ed25519-Löschnachweise — vollständig offline.
2. **Autarkes Physical-AI-Langzeitgedächtnis (Robotik, Embedded-KI auf ARM64/x86_64):** Deadline-gebundener Anytime-Abruf, lock-freier Beobachtungs-Ingest, monotones Zeitmodell ohne Wanduhr-Abhängigkeit, bitemporale Relationen/Wissensgraph und deterministische Kognition — unter strikten RAM-, Flash- und Energiebudgets.

**Sechs verbindliche Produktversprechen:**
1. **Crash-sicher:** Jeder Commit ist genau ein atomarer Log-Frame mit monotoner `CommitSeq` (`INV-COMMIT-1`). Nach Stromausfall startet der Store konsistent (`INV-RECOVER-1`).
2. **Budgetgebunden:** RAM (`max_ram_mb`), CPU-Fristen, Flash-Schreibvolumen (`WA`, TBW) und I/O-Bandbreite sind hart begrenzt.
3. **Nie im Regelkreis (`INV-ROB-1`):** Contextra steuert keine Aktoren und liegt niemals im Pfad einer Sicherheitsfunktion.
4. **Erklärbar & deterministisch:** Jedes Ergebnis trägt Herkunft, Zeit, Vertrauensstufe und Signal-Provenienz; gleiche Eingabe + Zustand + Seed liefern bytegleiche Ergebnisse.
5. **Nachweisbar löschbar:** Physische Entfernung aus aktiven Dateien in `data_dir` plus Subject-DEK-`CryptoShred` und extern prüfbarer Ed25519-`DeletionProof` innerhalb der klar dokumentierten Garantiegrenze (§9.2).
6. **Offline (`INV-EGRESS-1`):** Kein Netzwerkport im Kern, keine Cloud-Pflicht, kein Cloud-Egress-Pfad im gesamten Kern und Robotikprofil.

### 2.2 Vier kanonische Erweiterungsnähte (`D-200`)

Alle B2B-, Robotik- und wiederhergestellten historischen Funktionen binden ausschließlich an diese vier Schnittstellen an (erzwungen durch `tests/arch`):

1. **Persistenz-Naht (`CommitApplier` + `_ctx.`-Präfix):** Alle Zustände (Dokumente, `_ctx.*`-Beobachtungen, `_ctx.relations`, Graph-Batches, Konsolidierungs-Provenienz, `RetentionPin`, versionierte Adaptivitätszustände) laufen ausschließlich als `CommitRequest` durch den einen Schreibweg des Stores (heute `LsmStorage::submit_commit`, Soll `Store::commit`). Nur Schlüssel gehen einen eigenen Weg nach `keys/` (§9.1). `EngineApplier` übernimmt bestätigte Commits in RAM-Sichten. Index-Dateien speichert die Engine über den Port `IndexCache`. Neue Fachfelder brauchen kein neues Plattenformat. Kein 2PC, kein Seitenpfad.
2. **Lese- und Frist-Naht (`QueryScope` + `SearchBudget` + `SearchLimiter`):** Kein Modul greift direkt auf den Store zu. Jeder Lesezugriff pinnt genau einen `CommitSeq` (`INV-SEARCH-1`), erhält die vorab berechnete `allowed: RoaringBitmap` (`D-202`) und prüft kooperativ `DeadlineGuard` alle `DEADLINE_CHECK_STRIDE = 64` [P] Schritte.
3. **Lösch- und Nachweis-Naht (`ErasureLayer` + `LayerScanner` + Provenienz-Kaskade):** Jedes zustandsbehaftete Modul implementiert `ErasureLayer` + `LayerScanner` und besteht `c1_idempotence` bis `c7_gate_respect` in `contextra-testkit`. Abgeleitete Artefakte (Relationen, Entitäten, Konsolidierungs-Zusammenfassungen) tragen zwingend Quellen-Provenienz (`derived_from` / `provenance_docs`).
4. **Fassaden- und Profil-Naht (`I-FAS-2`-Sub-Handles + `DeploymentProfile`):** `Contextra` bleibt auf ≤ 20 Methoden begrenzt (`crates/contextra/tests/api_surface.rs`). Domänen-APIs werden über geborgte Sub-Handles exponiert: `observations()`, `relations()`/`graph()`, `maintenance()`, `compliance()`.

### 2.3 Auflösung der sechs Dual-Purpose-Zielkonflikte

| Zielkonflikt | Verbindliche Lösung |
| --- | --- |
| **1. Checkpoints vs. Art. 17 DSGVO** | `contextra-checkpoint` bleibt hinter Feature `checkpoint` (Default aus) bis zur Implementierung der Tombstone-Restore-Sperre (`E-9`) und eines `WitnessLayer::Checkpoints`-Scanners. In `Regulated` sind unbereinigte Hardlinks im `data_dir` verboten. |
| **2. Konsolidierung & Graph vs. Art. 17 DSGVO** | Harte Provenienzpflicht (`derived_from` / `provenance_docs`). `erase` sperrt betroffene Ableitungen in `Gated` sofort und **löscht alle transitiven Ableitungen** als sicheren Default (`D-203`); deterministische Neuberechnung von Stufe-1-Zentroiden läuft ausschließlich nachgelagert im Hintergrund. Auto-Extraktion ist in `Regulated` aus. |
| **3. Wanduhr (Audit/TTL) vs. Offline-BootClock** | Ordnung, `TimeIndex` und kognitiver Decay nutzen ausschließlich `CommitSeq` bzw. `(boot_epoch, CLOCK_BOOTTIME)` (`INV-ROB-5`, `D-202`). Kalendarische Rechtsfristen nutzen `RetentionClass` mit **asymmetrischem Offline-Konservatismus** (§9.2): Mindestfristen zählen offline nur akkumulierte `CLOCK_BOOTTIME` (nie zu früh löschen), Höchstfristen erfordern in `Regulated` eine batteriegepufferte RTC oder NTS-Sync (`contextra doctor`-Gate) plus rückwirkenden Abbau nach Zeitsync. |
| **4. Office-Ingest & Wortschätze vs. Edge-Footprint** | Optionale Cargo-Features `ingest-office` (`contextra-ingest`) und `domain-vocabs` (`contextra-text`): im B2B-CLI/MCP standardmäßig an, im Robotik-Edge-Build per `--no-default-features` abwählbar (`D-195`). |
| **5. Cloud-Egress-DLP vs. Offline-Garantie** | Striktes Egress-Verbot (`INV-EGRESS-1`) im Kern und Robotikprofil. Optionales B2B-Cloud-Sanitisierungs-Gateway nur als separates Ring-4-Crate (`contextra-egress-guard`, Release 1.2+), nie im Robotik-Dependency-Graphen. |
| **6. Adaptivität vs. Determinismus & Sicherheit** | Vollständige Isolation in Ring-3-Crate `contextra-adapt` (Release 1.2, Feature aus, ≤ 2 % CPU), verpflichtender Schattenmodus (`INV-ROB-8`), harte Klemmen, korrigierte Mathematik (`D-204`) und automatischer Rückfall auf feste Baselines. |

### 2.4 Release-Stufen, Lieferform und Lizenz (`D-171`, `D-172`, `D-195`)

- **Release 1.0 („Verified Core & Compliance Bridge“ — Gate A):** Messbar gehärteter Speicherkern auf Linux (`x86_64`, `aarch64`), Speicherkern nach bestandener Abnahme, gehärtet oder neu gebaut (`D-207` Abschnitt 1.5), samt `O_DIRECT` + S3-FIFO, `INV-ENOSPC-1` + CoW-FS-Sperre, kaltem Neuladen nach Sync-Fehlern und geordnetem Herunterfahren; SQ8-in-RAM + `f32`-Nachbewertung aus dem Log + ARM64-NEON-`u8`, Pre-Scope-Retrieval + SQ8-Crossover + ACORN-1 + RRF, getrenntes Schlüsselmedium `keys/subjects.kdb` + Subject-DEK-`CryptoShred` + zweistufiges `verify-erased` + Ed25519-`DeletionProof` v4 + Log-Kette + PII-freies Audit-Log + `RetentionClass`/`LegalHold` (`Hold-DEK`) + HPKE-Export + `mlock` + CRA-SBOM.
- **Release 1.1 („Physical-AI-Profil, C-ABI, Weltmodell, Kalibrierung & Kognition“ — Gate B):** `search_within`/`recall_within` (L1-/L2-Permits), `try_observe` (P0–P3 mit P0-Coalescing), `(boot_epoch, CLOCK_BOOTTIME)` + `TimeIndex`, `erase_source`, `RetentionPin`, Profil `Micro`, gehärtete C-ABI `contextra-ffi` + externe ROS-2-Brücke (Actions), Rohfeature-Kalibrierung & statische Split-Conformal-Abstention (`ECE ≤ 0,05`, `AUROC ≥ 0,80`), vertikale `_ctx.relations`-/`contextra-graph`-Verschmelzung (Hyperkanten, gewichtetes Forward-Push-PPR, PathRAG, Leiden, `CONTRADICTS`, Edge-Reinforcement, `RelationIndex` mit `ErasureLayer`/`c1`–`c7`), Clean-Room-Habituation, korrigierter `StepFloor`/adaptiver Decay, Konsolidierung Stufe 1 + Transitivity Veto + Grounding, `ClmScratchpad` + Missionsschleife/DLQ, optionaler Reranker, `DiBuD`, `AdaptiveEf`, Checkpoints mit Tombstone-Restore-Sperre (`E-9`).
- **Release 1.2 („Schatten-Adaptivität & Großskalierung“ — Gate C):** `contextra-adapt` (Velocity-PI, Homöostat, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, Online-ACI, IPS, Replicator), DiskANN (Vamana), RaBitQ, Konsolidierung Stufe 2 + GASP-Grounding, KV-Cache/KIVI (neuer Port in `contextra-ports`), `contextra-py`, optionales Ring-4-`contextra-egress-guard`.
- **Lizenzmodell (`D-172`, `D-195`):** **Ist (Statisch geprüft):** `Cargo.toml` deklariert `MIT OR Apache-2.0`. **Soll / Ziel vor 1.0 (`B-30`, nur auf Anweisung des Besitzers):** Dual-Licensing (**AGPLv3 + kommerzielle OEM-Lizenz**) plus gebührenfreie Startup-/Pilot-Evaluierungslizenz.
- **Dauerhafte Nicht-Ziele:** Echtzeitsteuerung/Aktorik (`INV-ROB-1`), Rohsensor-/Audio-/Video-Verarbeitung, In-Process-LLM-Inferenz im Kern, WASM-Merge-Operator, Legacy-2PC, wählbare Storage-Backends (`redb`/`sled`; `redb` dient nur als Vergleich in Tests und als Rückfall nach `D-207` Abschnitt 1.5), GUI, eigene Benutzerverwaltung, Cloud-Egress im Kern, Rechtsberatung.

### 2.5 Einsatzprofile (`DeploymentProfile`, `D-192`, `D-201`, `D-207`)

Jedes Profil erfüllt streng $\sum \text{Teilbudgets} \le 0{,}88 \cdot \text{max\_ram\_mb}$ (≥ 12 % Sicherheitsmarge) sowie `INV-ENOSPC-1`: $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min} \rceil$ mit $B_{\min} = \lceil 1{,}15 \cdot (\text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 4\text{ MiB}) \rceil$. Ungültige Kombinationen werden in `ContextraBuilder::build()` fail-closed abgelehnt (`INV-CFG-1`); Überschreibungen dürfen Grenzen nur verschärfen. Die Tabelle ist **Soll**: Im Code existiert bisher nur `Standard` ohne diese Grenzen.

| Eigenschaft | `Micro` (1.1+) | `Edge` | `Standard` / `Base` | `Regulated` |
| --- | --- | --- | --- | --- |
| Referenzhardware | R0 (Cortex-A, 1 GB, eMMC) | R2 (Jetson Orin NX 16 GB, NVMe) | R1 (x86_64 IPC, ≥ 16 GB, NVMe) | R1 / R2 (Pflege, Klinik, öffentl. Raum) |
| Hartes `max_ram_mb` | `128 MiB` (`97` geplant, `112` Grenze) | `512 MiB` (`332` geplant, `450` Grenze) | `4.096 MiB` (`2.232` geplant, `3.604` Grenze) | wie `Standard` |
| Zeigertabelle (aktiv + eingefroren) | `2 MiB` | `8 MiB` | `64 MiB` | `64 MiB` |
| Umlagern und Indexbau, Spitze | `8 MiB` | `32 MiB` | `128 MiB` | `128 MiB` |
| S3-FIFO Cache (`O_DIRECT`) | `16 MiB` (`2` Shards) | `64 MiB` (`8` Shards) | `512 MiB` (`32` Shards) | `512 MiB` (`32` Shards) |
| Vektor-RAM-Kappe (nur SQ8 + Topologie) | Flat SQ8 (`≤ 28 MiB`, Ziel `≤ 50k×384d ≈ 18,3 MiB`) | SQ8 + ACORN-1 (`≤ 72 MiB`, `100k×384d`) | SQ8 + ACORN-γ (`≤ 512 MiB`, `≤ 500k×384d`) | wie `Standard` |
| `MAX_FILE_BYTES` `[F]` | `4 MiB` | `16 MiB` | `64 MiB` | `64 MiB` |
| `LOG_SEGMENT_BYTES` `[F]` | `2 MiB` | `8 MiB` | `32 MiB` | `32 MiB` |
| `MAX_RECORD_BYTES` `[F]` | `256 KiB` | `1 MiB` | `4 MiB` | `4 MiB` |
| `erase_reserve_bytes` `[F]` | `≥ 16 MiB` | `≥ 64 MiB` (Vorgabe `128 MiB`) | optional (`≥ 192 MiB` wenn an) | **`≥ 192 MiB` (Pflicht)** |
| Durability & Log-Schutz | `Synced` + Kette | `Synced` + Kette (opt. AEAD) | `Synced` + Kette + AEAD | **`Synced` + Kette + AEAD (Pflicht)** |
| Verschlüsselung & Argon2id | Opt. (`19 MiB, t=3, p=1`) | Empf. (`64 MiB, t=3, p=4`/TPM2) | Standard (`64 MiB, t=3, p=4`) | **Pflicht** (TPM2 Signed PCR + Recovery) |
| `SameDevicePolicy` (`D-191`) | `Warn` | `Warn` | `Allow` | **`Reject`** |
| Offline-Frist für Höchstfristen (`OFFLINE_PII_GRACE`) | 7 Tage Boot-Zeit | 7 Tage Boot-Zeit | 7 Tage Boot-Zeit | **0 Tage** (sperren bis zur Uhrbestätigung) |
| Löschfrist nach Rückzug `[P]` | 7 Tage | 7 Tage | 7 Tage | **24 Stunden** |
| CoW-FS (`btrfs`/`ZFS`) | abgelehnt | abgelehnt | abgelehnt (Ausnahme `allow_cow_fs`) | **abgelehnt** |
| `ComputePool`-Threads | `1` | `≤ 2` | automatisch | `≤ 2` |
| Hintergrund-I/O-Limit `[P]` | `8 MiB/s` | `32 MiB/s` | `None` | `32 MiB/s` |
| WA-Alarm / TBW-Schutz | `WA > 4` + Tages-TBW | `WA > 6` + Tages-TBW | `WA > 8` | `WA > 8` |
| Löschmodus & Nachweis | Physisch (`Purged`) | Physisch + opt. Subject-DEK | Subject-DEK + Physisch | **Subject-DEK + Ed25519-Proof + Audit** |

**Zweiphasiges Boot-Budget (`Micro`):** Argon2id (`19 MiB`) läuft zwingend in Phase 1 (*vor* Allokation von Block-Cache, Zeigertabelle, Vektor-Index und Umlagerungspuffer) und gibt seinen zeroizten Arbeitsbereich frei, bevor die Steady-State-Strukturen (`≤ 112 MiB`, `16 MiB` Reserve) allokiert werden. Größere Rohdokumente (`MAX_INGEST_DOC_BYTES = 10 MiB`) werden vor dem Commit zwingend im Chunker in Records `≤ MAX_RECORD_BYTES` zerlegt.

---

## 3. Architektur, Ringe, Workspace-Topologie und EPAG (`D-200`)

Die verbindliche, automatisch aus `cargo metadata` erzeugte Übersicht aller Workspace-Mitglieder, Abhängigkeiten und Cargo-Features steht in **[`docs/WORKSPACE_MAP.md`](WORKSPACE_MAP.md)** (**Verifiziert**).

### 3.1 Ring-Modell (`capabilities.toml`, geprüft durch `tests/arch`)

Abhängigkeiten zeigen ausschließlich in denselben oder einen niedrigeren Ring (`INV-LAYER-1`). Ring 0 ist frei von `tokio` in normalen `[dependencies]` (`INV-LAYER-2`). `unsafe` ist ausschließlich in den Unsafe-Inseln erlaubt (`INV-UNSAFE-1`: `contextra-sys`, `contextra-simd`, ab 1.1 `contextra-ffi`); alle anderen Crates tragen `#![forbid(unsafe_code)]`.

| Ring | Crates (Ist-Stand & Ziel) | Rolle | Release |
| --- | --- | --- | --- |
| **Ring 0** | `contextra-types` | Domänentypen, IDs (`DocId` 64-Bit, `D-206`; `TenantId` ohne `Default`), `ContextraError`, `DeploymentProfile`, `SearchBudget`, `DetMap`, `DecayFunction`, alle Kernkonstanten (einzige Quelle) | 1.0 |
| **Ring 0** | `contextra-ports` | Traits: `Clock`, `BootClock`, `DeadlineTimer`, `Rng`, `Vfs`, `Embedder`, `CommitApplier`, Soll `KvRead`, `KvCursor`, `CommitSink` (+ `CommitHandle`), `IndexCache`, `BackupSource`, `Vfs9` (ersetzen `StorageEngine`, `D-207`, `D-209`), `ErasureKernel`, `ErasureLayer`, `LayerScanner`, `LayerWitness`, `GroundingValidator`, `MetricsSink` | 1.0 |
| **Ring 0** | `contextra-sys` | **Unsafe-Insel 1:** `fsync`, `fdatasync`, `sync_dir`, `write_atomic`, `DirLock`, Soll `O_DIRECT` mit ausgerichteten Puffern, `POSIX_FADV_DONTNEED`, `preallocate`, `statfs` (CoW-Prüfung), `CLOCK_BOOTTIME`/`boot_id`, `mlock` | 1.0 |
| **Ring 0** | `contextra-simd` | **Unsafe-Insel 2:** Distanzkerne (`f32`, `f32_bytes`, `u8`/SQ8) für AVX2, AVX-512, ARM64-NEON, Scalar mit Laufzeit-Dispatch | 1.0 |
| **Ring 0** | `contextra-crypto` | AES-256-GCM-SIV, HKDF, Argon2id, `KeyProvider`, `SubjectKeyRegistry`, Ed25519-`DeletionProof`, Key-Commitment, Audit-HMAC, HPKE (RFC 9180), Zeroize | 1.0 |
| **Ring 0** | `contextra-vector` | Flat-SQ8 (+ `f32`-Nachbewertung aus dem Log-Record), SQ8-Quantisierer, HNSW, ACORN-1/ACORN-γ, `AdaptiveEf` (1.1), DiskANN & RaBitQ (1.2) | 1.0 |
| **Ring 0** | `contextra-text` | BM25, BM25F, Block-Max-WAND, `search_stoppable`, deutscher/englischer Analyzer + Kennungs-Tokenizer, Feature `domain-vocabs` | 1.0 |
| **Ring 0** | `contextra-graph` | CSR-Graph, gewichtetes Forward-Push-PPR, Hyperkanten, Leiden, Konnektivität, Edge-Reinforcement, `GraphErasure` (Feature `graph`, 1.1) | 1.1 |
| **Ring 1** | `contextra-store` | **Ist:** LSM, WAL `MFW5`, Segmente `CSG2`, SSTable V5, Manifest, S3-FIFO-Cache, `BudgetLedger`. **Soll (`D-207`):** Wert-Log, Schlüsselindex, Superblock und Checkpoint, Index-Cache, Umlagerung, Löschkern; ohne `tokio`, `ahash`, `rand` | 1.0 |
| **Ring 1** | `contextra-checkpoint` | Sicherung und Wiederherstellung auf Basis der Store-Checkpoints + Löschliste als Restore-Sperre (`E-9`, Feature `checkpoint`, 1.1) | 1.1 |
| **Ring 2** | `contextra-ingest` | Einziger Chunker, Beobachtungsvalidierung, Feature `ingest-office` (PDF/DOCX/RTF/LaTeX/E-Mail) | 1.0 |
| **Ring 2** | `contextra-infer-http` | Lokale HTTP-/Unix-Socket-Embeddings (`localhost`-only, `INV-EGRESS-1`) | 1.0 |
| **Ring 3** | `contextra-engine` | Collections, Dokumentmodell, `EngineApplier`, Pre-Scope-Hybridsuche, Fusion (RRF/`DiBuD`), Rohfeature-Kalibrierung/Abstention, Packer, Löschkette, `_ctx.relations` + PathRAG, Habituation, Decay, Konsolidierung, `ClmScratchpad` | 1.0 / 1.1 |
| **Ring 3** | `contextra-adapt` | Velocity-PI, Homöostat, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, Online-ACI, IPS, Replicator (Feature-gegatet, Schattenmodus) | 1.2 |
| **Ring 4** | `contextra`, `contextra-cli`, `contextra-mcp`, `contextra-ffi` (1.1) | Öffentliche Fassade (`I-FAS-2` ≤ 20 Methoden + Sub-Handles), CLI, Stdio-MCP-Server, **Unsafe-Insel 3** C-ABI (`contextra-ffi`, 1.1) | 1.0 / 1.1 |
| **Tooling** | `contextra-testkit`, `tests/arch`, `tests/e2e`, `contextra-bench`, `storebench` | Fehlerinjektion, Crash-Enumeration, Architektur-Gates, E2E-Abnahme, Benchmarks/Replay | 1.0 |

### 3.2 Verifizierte Ist-Bestandsaufnahme & EPAG-Wiederherstellung (`D-200`)

Alle 23 historischen Referenz-Commits (Kategorie B) sowie 16 von 17 Kategorie-C-Algorithmen wurden am 2026-12-16 im lokalen Git-Repository **statisch geprüft**; einzig **Habituation** existiert nicht in der Git-Historie und wird im Clean-Room neu implementiert.

- **Kategorie A (im `HEAD`, verdrahten/optimieren):** `ACORN` (`contextra-vector`), `SQ8` (Dual-RAM auf SQ8-resident + `f32`-Nachbewertung aus dem Log umstellen), `AdaptiveEfStateMachine` (derzeit `#[cfg(test)]`), `BM25`/`Block-Max-WAND`/`search_stoppable` (`contextra-text`), `BootClock`/`DeadlineTimer`/`DecayFunction`, laufender `_ctx.relations`-Pfad (`contextra-engine`), `contextra-graph` (10.545 LOC, `ahash` → `DetMap`), `contextra-checkpoint` (erst nach `E-9`).
- **Kategorie B (verifizierte Git-Anker, EPAG-Portierung):** Ed25519 `DeletionProof` v3/v4 (`ea157f1cb`, `a11f9e579`, `5b213a3b8`), WAL-Verkettung (`b44620591`, `be04a41a5`, `e86159566`; nur Testvektoren, die Log-Kette aus `D-207` ersetzt sie), `ScopeKeyring` (`5eb77c97d`), `mlock`-Vault (`4e4d6e915`), Hyperkanten (`ba8a1832b:archiv/v0/crates/contextra-graph/src/hyperedge.rs`), Maintenance/Konsolidierung (`ce6505785`, `fed037d62`, `6d35858ff`, `30eec4fb5`), Kantenverstärkung/Widerspruch (`278ca40ca`, `a8f95726a`), `ClmScratchpad` & `StateGraph` (`4efb4ced3`, `33c14ae49`), `contextra-adapt` (`ba8a1832b`, `a6021318e`, `6ad439d27` — mathematisch korrigiert nach `D-204`).
- **Kategorie C (verifizierte Git-Anker in `ba8a1832b` / `076a9882e` / `d7d9de6f2`, EPAG):** `platt.rs`, `isotonic.rs`, `conformal.rs`, `dibud/`, `transitivity_veto.rs`, `path_rag/`, `community.rs` (Leiden), `catoni` (`drift.rs`), `replicator.rs` (`d7d9de6f2`), `quantize_rabitq.rs`, `diskann/`. **Clean-Room:** `habituation`.
- **EPAG-Regel:** Isolierte Entnahme (**Extract**, nur bei < 500 LOC isolierbarem mathematischem Kern mit Tests, sonst Clean-Room) → Härtung auf `R-1`/`R-3`/`R-5` (**Purify**) → Anbindung nur über die 4 Nähte (**Adapt**) → Freigabeleiter `G0`–`G5` (**Gate**).

---

## 4. Engineering-Regeln (`R-1`–`R-14`) und Invariantenregister

### 4.1 Engineering-Regeln

- **R-1 Zero-Panic & kein stilles Verwerfen (`D-85`, `D-93`, `D-204`):** **Ist (Verifiziert):** Workspace-Lints und `-F`-CI-Gate verbieten `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`; `await_holding_lock` und `await_holding_refcell_ref` stehen in `Cargo.toml` auf `deny`. **Soll vor 1.0:** Das `-F`-CI-Gate wird workspace-weit um `await_holding_lock`, `await_holding_refcell_ref` und `string_slice` erweitert; Parser, Codecs, Kryptografie und Budget-Accounting nutzen strikt `checked_*`/`saturating_*`-Arithmetik (`clippy::arithmetic_side_effects`). Kein stilles Verwerfen (`Result::ok`, `unwrap_or_default` über `clippy.toml` eingeschränkt).
- **R-2 Unsafe-Inseln & Geheimnisse (`E-57`, `D-190`):** `#![forbid(unsafe_code)]` überall außer `contextra-sys`, `contextra-simd` und `contextra-ffi` (1.1). Jeder `unsafe`-Block trägt `// SAFETY:`. Schlüsseltypen implementieren weder `Clone`, `Default` noch `Serialize`, nur geschwärztes `Debug`, und `ZeroizeOnDrop`.
- **R-3 Determinismus & Cross-ISA (`D-185`, `D-208`):** Zeit ausschließlich über `Clock`/`BootClock`, Zufall über `Rng` (`OsRng` nur in Allowlist für Krypto/Salts). Keine `std::collections::HashMap`/`HashSet` in Entscheidungslogik; stattdessen `DetMap`/`DetSet` (fester Seed) oder `BTreeMap` (Pflicht bei ausgaberelevanter Iteration und unbegrenzten Fremdschlüsseln). Gilt auch für `contextra-graph` (`B-44`). **Cross-ISA (`x86_64 == aarch64`):** SQ8-Bulk-Scans akkumulieren bit-exakt in `i32`; Top-`3·k`-`f32`-Rescoring nutzt eine feste, FMA-freie `f64`-Reduktion, sodass Rankings über AVX-512, AVX2, NEON und Scalar bit-identisch sind.
- **R-4 Durable Write (`D-84`, `D-109`, `D-207`):** Einziger Durable-Write-Pfad ist `contextra-sys` (`fsync`, `fdatasync`, `sync_dir` → `DirSyncStatus`, `write_atomic`, `DirLock`). Nach echtem `sync_*`-Fehler ist der Handle `Poisoned` — kein zweiter `fsync`-Versuch (`fsyncgate`, `D-201`). **Ist:** Segmentdateien entstehen in `staging/` und werden unter `FLUSH_MUTEX` veröffentlicht. **Soll:** Dateien mit einmaligen Namen werden gesichert (`fsync`, `sync_dir`) und erst durch den Superblock sichtbar; `DurableFileWitness` erzwingt die Reihenfolge (`INV-PUB-1`, `INV-PUB-2`).
- **R-5 Vollständige Lock-Ordnung (`D-112`, `D-204`, `D-207`):** Kein `.await` unter synchronem Lock. **Ist (Verifiziert):** `crates/contextra-store/src/lsm/lock_order.rs` prüft im alten Kern 10 Store-Ränge unter `debug_assertions`. **Soll vor 1.0:** Der Rang ist ein Typparameter (`RankedMutex<T, RANK>`); eine falsche Reihenfolge übersetzt nicht (`INV-LOCK-1`). Datei-I/O unter Lock ist im Kern nur unter `PUBLISH` erlaubt. Eine Ordnung gilt für alle Workspace-Crates:
  `5 DOC_STRIPES (nur bis Gated) → 10 LANES → 20 PUBLISH → 30 VIEW → 40 INDEX_BUILD → 45 INDEX_GRAPH → 50 KEYS → 60 PINS → 70 BLOCK_CACHE`.
- **R-6 Fehlerdesign & Typ-Invarianten (`D-110`, `D-208`):** `size_of::<ContextraError>() <= 24` (**Verifiziert**), neue Varianten nur am Ende, vollständiges Mapping auf Fehlerklassen (`Input`, `Config`, `Io`, `Corruption`, `Capacity`, `Deadline`, `Policy`, `Internal`). Maßgeblich ist die Abbildung im Code (`D-206`): `ErasureError::Busy` → `Overloaded`, `InsufficientSpace` → `ReadOnlyDegraded`. `ErasureError::Io` trägt PII-freie strukturierte Fehlerstufen (`ErasureIoStage`) plus optionales `errno` ohne Dateipfade oder Nutzdaten. JSON-Fehler tragen nie Eingabewerte. Reservierte Null-IDs werden als Typ ausgeschlossen (`EntityId(NonZeroU64)`).
- **R-7 Lieferkette & CRA-Gate (`D-203`):** Gepinnte Toolchain (`rust-toolchain.toml`, Rust 1.89.0), `--locked` überall, `cargo deny check` + `cargo audit` (0 Advisories, 0 Ban-/Lizenzverstöße) sowie automatische **CycloneDX-1.6-SBOM** (`cargo cyclonedx`) je Release-Artefakt.
- **R-8 Prüfsummen (`D-207`):** BLAKE3 für Dateidigests und Frame-Kette, XXH3 (64 Bit je Record und Block, `Xxh3_128` für nicht-kryptografische Schlüssel), CRC-32 IEEE nur für kurze Köpfe und den alten Kern. Jede Prüfsumme eines Datensatzes bezieht `store_id`, `segment_id` und Offset ein. CRC-32C wird nicht eingeführt.
- **R-9 Build-Profile:** `[profile.release]` und `[profile.bench]` setzen `overflow-checks = true` (**Verifiziert** in `Cargo.toml`). `contextra-ffi` DARF ausschließlich mit `panic = "unwind"` (`[profile.release]` oder dediziertes `[profile.release-ffi]` mit `lto = "fat"`, `panic = "unwind"` — **niemals** `release-dist` oder `release-abort`) gebaut werden; ein `#[cfg(panic = "abort")] compile_error!(...)`-Gate in `contextra-ffi` erzwingt dies fail-closed (`D-204`).
- **R-10 I/O-Fehlerpfade (`D-56`, `D-176`, `D-201`, `D-207`):**
  - Sync-Fehler im Log ⇒ offene Commits `DurabilityOutcomeUnknown`, Store `Poisoned`, kein Retry; Lesen bis zum bestätigten Stand, Schreiben erst nach kaltem Neuladen (§5.5).
  - `ENOSPC` bei Hintergrundarbeit ⇒ `ReadOnlyDegraded`; Lesen und `erase` bis `Purged` bleiben funktionsfähig.
  - `ENOSPC` beim Anhängen ⇒ `RESERVE` freigeben (`INV-ENOSPC-1`), `Rejected(ReadOnlyDegraded)`, `erase` läuft weiter; nach Freiplatz wird `RESERVE` neu angelegt.
  - Fehler beim Anwenden auf eine Index-Schicht ⇒ Schicht gilt als veraltet und wird neu gebaut; der Commit bleibt dauerhaft, der Store offen.
- **R-11 Produkt-Abnahme & Stromausfall-Gate (`D-183`):** E2E-Tests (`tests/e2e --features acceptance`) gegen das Release-Binary ohne Testfeatures. Pflicht-Gate: Crash-Enumeration an jedem beschriebenen Byte-Offset des Logs (am HEAD für `MFW5` grün). Für den neuen Kern kommen Superblock, Sektor-Teilmengen, LazyFS (≥ 3.500 Bestätigungen) und `dm-log-writes` hinzu (`D-207` Abschnitt 5.2).
- **R-12 Rot-Probe:** Jedes neue Gate wird einmal absichtlich rot geprüft.
- **R-13 Dokumentations-Wahrheit:** `tools/checks/docs_consistency.py` (K1–K10) sowie automatischer Abgleich von Konstanten und Signaturen gegen den Code sind Pflicht-CI-Gates.
- **R-14 Eine Definition je Konstante:** Jede Kernkonstante ist genau einmal in `contextra-types` definiert.

### 4.2 Vollständiges Invariantenregister

| Kürzel | Invariante |
| --- | --- |
| `INV-LAYER-1` | Abhängigkeiten zeigen ausschließlich in denselben oder einen niedrigeren Ring (`capabilities.toml`). |
| `INV-LAYER-2` | Ring 0 hat keine normale Abhängigkeit auf `tokio`. |
| `INV-UNSAFE-1` | `unsafe` ausschließlich in `contextra-sys`, `contextra-simd` und `contextra-ffi` (1.1). |
| `INV-TENANT-1` | `TenantId(0)` ist `SYSTEM` und reserviert; `TenantId` implementiert kein `Default`. |
| `INV-TENANT-2` | Mandanten sind hart getrennt (eigenes Store-Verzeichnis, eigener Schlüssel, kanonischer Decoder). |
| `INV-COMMIT-1` | Ein Commit ist genau ein atomarer Log-Frame mit monotoner `CommitSeq` (Ist `MFW5`, Soll Zielformat 9). |
| `INV-COMMIT-2` | Sichtbarkeit ist monoton: Ein Slot ist bei Snapshot `s` sichtbar gdw. `ins_seq <= s < ret_seq`. |
| `INV-RECOVER-1` | Nach jedem Absturz sind alle bestätigten Commits sichtbar, kein unbestätigter halb sichtbar, Indizes konsistent. |
| `INV-RECOVER-2` | Eine entfernte Datei taucht nach Absturz nicht wieder auf (Veröffentlichung des neuen Standes vor Dateilöschung). |
| `INV-WAL-TRUNC-1` | Bestätigte Commits werden nie abgeschnitten (Ist: High-Water-Mark im Manifest; Soll: `durable_seq` im Frame, `INV-LOG-2`). |
| `INV-COMPACT-1` | Umlagern entfernt eine Tilgung erst, wenn kein aktiver Snapshot und keine ältere Fassung sie braucht. |
| `INV-PUB-1` | Keine Datei wird referenziert, bevor Inhalt und Verzeichniseintrag gesichert sind (`DurableFileWitness`). |
| `INV-PUB-2` | Alte Dateien verschwinden erst nach der Umschaltung des Superblocks. |
| `INV-LOG-1` | Bestätigte Log-Seiten werden nie überschrieben, Segmente nie wiederverwendet. |
| `INV-LOG-2` | Ein beschädigter bestätigter Frame wird nie still gekürzt. |
| `INV-LOG-3` | `visible_seq` überholt nie den bestätigten Stand. |
| `INV-CACHE-1` | Jede Index-Datei kann fehlen, ohne dass eine Antwort falsch wird. |
| `INV-CACHE-2` | Ohne vollständige Sichtbarkeit, Rechte und Löschsperren gibt es keine Treffer, sondern `degraded_signals`. |
| `INV-IDEM-1` | Derselbe Idempotenzschlüssel erzeugt höchstens einen Commit; außerhalb des Fensters wird abgelehnt. |
| `INV-ID-1` | `segment_id`, `subject_id`, `dek_id` und `CommitSeq` werden nie wiederverwendet. |
| `INV-INLINE-1` | Daten mit Personenbezug stehen nie als direkter Wert im Schlüsselindex. |
| `INV-LOCK-1` | Locks werden nur mit steigendem Rang genommen (Typparameter). |
| `INV-ASYNC-1` | Der Store enthält keinen asynchronen Dateizugriff und hängt nicht von `tokio` ab. |
| `INV-MEM-1` | Große Puffer existieren nur gegen eine Reservierung im `BudgetLedger`. |
| `INV-ENOSPC-1` | Löschen gelingt bei 100 % Füllstand: `MAX_FILE_BYTES` ist hart an `erase_reserve_bytes` gekoppelt (`>= ceil(1,33 · B_min)`); CoW-Dateisysteme werden abgelehnt (`D-201`, `D-207`). |
| `INV-DURABILITY-1` | `MemoryOnly` ist mit Löschnachweis und mit Profil `Regulated` unvereinbar. |
| `INV-DELETE-1` | Ein `DeletionProof` entsteht ausschließlich **nach** vollzogener Bereinigung (`Purged` bzw. `Restricted` bei `LegalHold`) **und** vollständig geleerter persistenter Graph-Löschqueue für dieses Subjekt (`pending_graph_ops(subject) == 0`). |
| `INV-DELETE-3` | `erase(Purged)` meldet Erfolg nur nach beanstandungsfreiem zweistufigem `verify-erased` (§9.2). |
| `INV-KV-DELETE-1` | Löschnachweis mit kryptografischer Absicherung erfordert Subject-DEK-`CryptoShred` (`D-203`). |
| `INV-DELETE-4` | Nach `Purged` kennt kein Superblock-Platz eine Datei mit gelöschten Daten. |
| `INV-DELETE-5` | Zurückgezogene Daten sind spätestens zur Löschfrist des Profils physisch entfernt. |
| `INV-VEC-DEL-1` | Nach Vektor-Löschung mit HNSW-Reparatur zeigt kein Ghost-Pointer auf eine gelöschte ID. |
| `INV-GRAPH-DEL-1` | Nach Graph-/Relations-Löschung zeigt kein Zeiger auf gelöschte IDs; Entitäten verschwinden bei leerem `provenance_docs`. |
| `INV-GRAPH-LOCAL-1` | Graph-Löschkosten sind proportional zur lokalen Nachbarschaft (bis 1.000 Hyperkanten synchron, Rest über persistente Queue). |
| `INV-CLM-1` | Jede Änderung am `ClmScratchpad` erzeugt einen hash-verketteten Auditeintrag; gepinnter Basiskontext ist unveränderlich. |
| `INV-ROB-1` | **Keine Aktorik:** Contextra erzeugt nie Steuerbefehle; Gedächtnisinhalt löst ohne Prüfung der Steuerebene keine Aktion aus. |
| `INV-ROB-2` | **Nie blockieren:** Schreib- und Leseaufrufe der Steuerebene sind strikt deadline-gebunden bzw. lock-frei (absoluter Vorrang vor P0-Speicherung bei Sättigung). |
| `INV-ROB-3` | **Herkunft Pflicht:** Keine `Observation` ohne `Origin` (`source_kind`, `source_id`, Zeit, `trust`; kein `Default`). |
| `INV-ROB-4` | **Vertrauensgrenze:** `Perceived` wird nie automatisch zu `Verified` oder `HumanProvided`. |
| `INV-ROB-5` | **Monotone Zeit:** Ordnung und kognitives Vergessen nutzen `CommitSeq` bzw. `(boot_epoch, CLOCK_BOOTTIME)`, nie die Wanduhr. |
| `INV-ROB-6` | **Festes Budget:** Jede Hintergrundaufgabe ist RAM-/CPU-/I/O-/TBW-budgetiert und unterbrechbar. |
| `INV-ROB-7` | **Schutz durch `RetentionPin`:** Gepinnte Einträge unterliegen weder Decay noch automatischer Verdichtung; nur explizite Löschung greift. |
| `INV-ROB-8` | **Schattenpflicht:** Adaptive Algorithmen beeinflussen Produktivergebnisse erst nach bestandenem G3-/G4-Gate. |
| `INV-ROB-9` | **Überlast-Fairness (koalesziert):** Reservierte P0-Warteschlangenhälfte (`P0_QUEUE_RATIO = 0.5`) mit deterministischem Coalescing je `(source_id, event_code)`; bei Sättigung distinkter P0-Ereignisse sofort `CTX_ERR_P0_OVERFLOW` + Alarm ohne Blockieren (`D-204`). |
| `INV-PID-1` | Velocity-PI-Regler klemmt das Stellglied strukturell (Anti-Windup). |
| `INV-SEARCH-1` | Alle Signale einer Anfrage lesen denselben gepinnten `CommitSeq`. |
| `INV-CUTOVER-1` | Ein Cutover zwischen Pin und Sicht erzeugt weder leere Scopes noch unbegrenzte Retries (`ViewSlot { current, previous }`, `MAX_CUTOVER_RETRIES = 64` → `Err(Conflict)`, `D-208`). |
| `INV-VIEW-2` | **Sichtvollständigkeit und Sichtkosten (gilt für den Zielentwurf Format 9S, `D-209`):** Alles, was ein Lesezugriff braucht (`visible_seq`, `generations`, Zeigertabelle, Schlüsselläufe, Datei-Handles), liegt im publizierten `Arc<StoreView>`; ein Leser berührt danach keinen weiteren gemeinsam veränderlichen Zustand. Die Zeigertabelle ist strukturteilend, sodass eine Publikation `O(k · log32 n)` kostet und nicht `O(n)`. Einzige Ausnahme ist das Löschgate: Es wird je Zugriff live geprüft, damit `erase` auch für laufende Snapshots sofort wirkt (`INV-DELETE-2`). |
| `INV-SEARCH-2` | Fehlt ein Signal, entsteht nie ein stilles Teilergebnis (`degraded_signals` Pflicht). |
| `INV-SEARCH-3` | Mandant, Scope, ErasureGate, Bitemporalität und Filter greifen als Pre-Scope **vor** Signalausführung und Top-`k`-Kürzung; Cache-Zustand verändert Ergebnisse nie. |
| `INV-MCP-1` | Jedes MCP-Werkzeug hat eine explizite Kategorie; Catch-all ist `CodeExecution` (fail-closed). |
| `INV-MCP-2` | `drop_collection` und `contextra_erase` lehnen ohne `confirm: true` ab (Nicht-Bool = `false`). |
| `INV-EGRESS-1` | Im Kern und Robotikprofil existiert kein Code-Pfad für Datenabfluss außerhalb von `localhost` / Unix-Socket. |
| `INV-CFG-1` | Ungültige Konfigurationskombinationen verhindern den Start fail-closed; nie stille Degradation. |
| `INV-CFG-2` | Es gibt keine Store-Konfiguration ohne Profil. |

---

## 5. Speicher-Engine, Durability, Linux-I/O und RAM-Budget (`contextra-store`, `D-196`, `D-201`, `D-207`)

**Lesehilfe.** Im Produkt läuft heute der alte Kern mit Format 8 (§5.1). Er wird zuerst abgenommen (§5.8). Der neue Kern mit Format 9 (§5.2 bis §5.7) ist Zielentwurf und wird nur gebaut, wenn die Abnahme scheitert. Wo andere Abschnitte „Soll 1.0“ mit dem neuen Kern verbinden, gilt das unter dieser Bedingung. Byte-Layouts, Signaturen und Herleitung stehen in [`D-207`](entscheidungen/D-207-store-kern.md); bei Formatfragen ist dessen Abschnitt 3.6 maßgeblich.

### 5.1 Ist-Stand am HEAD (`STORE_FORMAT = 8`, Verifiziert / Statisch geprüft)

- **Schreibweg:** `LsmStorage::submit_commit` schreibt je Commit einen `MFW5`-Frame, sichert Gruppen mit einem `fdatasync` und wendet sie auf MemTable und Engine-Sichten an. Am `HEAD 6a0c70380` umgesetzt (`D-208`): `WAL_ZERO_BUF_BYTES = 4 KiB` (vermeidet die ~16×-Large-Folio-Verzerrung auf Linux ≥ 6.16) + Hintergrund-Pre-Warming für Segmentrotation (`9f7752f15`), `EraseReserve::fill()` via `fallocate(0)` statt synchroner 128-MiB-Nullung (`427667c71`), 128-B-`CachePadded`-Shards für `BlockCache` und `BudgetLedger` (`9af012a9d`), PII-freies `ErasureIoStage` + `flush_mutex`-Synchronisation (`3c768ac10`) sowie der HNSW-Klippen-Fix `search_into >=` / `RECALL_EF_FLOOR = 128` / `calibrate_ef` (`c04fc47a4`).
- **Ablage:** Inhalte liegen doppelt vor, als SSTable V5 und als `CSG2`-Segment. Das Manifest (Magic `CMAN`, lesbare Altform `MFMN`) verweist auf beide.
- **Vorgaben im Code:** `use_mmap = false`, `S3FifoCacheBackend`, `WalTailPolicy::Quarantine`, `erase_reserve_bytes = 0`, `reject_cow_fs = false`. `SstableReader` nutzt noch kein `O_DIRECT` (`B-546`, Double Buffering). Eine Dateigrößen-Kappe gibt es nicht.
- **Bekannte Schwächen:** Das Manifest kann auf eine fehlende Datei zeigen (`D-207` Abschnitt 2.4, früher `B-511`); Segmente sind nach einem Absturz nur nutzbar, wenn sie auf dem letzten Stand sind; reale Format-8-Geräte-WA bei `grp = 1` liegt durch Prezero + Doppelflush bei ~6,0–6,1× (`D-208`).
- **Prüfstand (Baseline 17.12.2026):** 5/5 erschöpfende Power-Loss-P6-Tests, 753 Store-Tests über 6 Läufe, 11.244 echte `fsync`/`fdatasync`-Syscalls (`strace`), 50 `SIGKILL`-Zyklen (4.788 quittierte Writes, 0 Verluste, 0 Byte-Residuen nach Löschung gegenüber 2 bei SQLite) **Verifiziert**. Vollständige Sanitizer-Abdeckung (alle 13 Store-, 19 Engine- und 15 Vector-Targets unter TSan/ASan+LSan), Miri-Partition (`B-542`) und Hardware-WA (`EXP-1`/`EXP-2`) werden in Phase 1 geschlossen (`D-208`).
- **Wartungsregel:** Der alte Kern bekommt Korrekturen für Befunde der Abnahme und `D-208` Phase 1/Spur A, aber keine neuen Fachfunktionen und keine Formatänderung. Vor Release 1.0 werden Bestände in Format 8 vom neuen Kern mit `UnsupportedStoreVersion` abgelehnt (bei Pilotdaten Exportwerkzeug vor `kern9`-Welle 3); ab Release 1.0 gilt Migrationspflicht (§5.3). Eine `redb`-Hybridlösung (`H1`/`H2`) ist keine Zielarchitektur (`F2` bleibt ausschließlich schlafender Notfall-Fallback in `D-207 §1.5`, `D-208 §2`).

### 5.2 Zielarchitektur: ein Log, ein Index, ein Publikationspunkt (Soll 1.0)

1. **Wert-Log als einzige Wahrheit.** Jeder Commit ist ein Frame im anfügenden Log. Jeder Inhalt steht genau einmal auf der Platte; Text und `f32`-Vektor liegen im selben Record.
2. **Schlüsselindex mit Zeigern.** Eine Zeigertabelle im RAM, höchstens vier Delta-Läufe und eine Basis auf der Platte. Einträge zeigen auf einzelne Records. Werte bis 128 Byte ohne Personenbezug liegen direkt im Index.
3. **Superblock als einziger Publikationspunkt.** `store.sb` hat zwei 4-KiB-Plätze und zeigt auf `ckpt-<id>.cckp`. Dateien tragen einmalige Namen und sind unsichtbar, bis ein Platz umschaltet. Es gibt kein Manifest und kein `rename`.
4. **Indizes sind Cache.** Text, Vektor, Graph, Metadaten und Sichtbarkeit werden gespeichert, aber nie vorausgesetzt. Fehlt eine Datei oder passt ihr Digest oder Fingerabdruck nicht, öffnet der Store trotzdem und baut die Schicht aus dem Log nach (`INV-CACHE-1`).
5. **Keine stille Lockerung:** Sichtbarkeit, Rechte, Taint und Löschsperren sind vollständig, bevor der erste Treffer herausgeht. Bis dahin meldet die Suche `degraded_signals` (`INV-CACHE-2`).
6. **Zwei eigene Threads.** Ein Commit-Thread schreibt das Log, ein Wartungs-Thread versiegelt, lagert um und veröffentlicht. Der Store hängt nicht von `tokio` ab.

**Wahrheit:** Log-Segmente, Löschsperren und Zähler im Checkpoint, Schlüssel unter `keys/`. Alles andere ist ableitbar.

### 5.3 Dateien und Formate (Soll, Zielformat 9)

| Datei | Inhalt | Schutz |
| --- | --- | --- |
| `store.sb` | zwei Plätze: Generation, `store_id`, Verweis auf den Checkpoint, `boot_epoch`, letzte Boot-Kennung, `erased_through`, Schließzustand | BLAKE3-256, dazu keyed BLAKE3 bei Verschlüsselung |
| `ckpt-<id>.cckp` | Dateiliste mit Digest, Nachspielpunkt, Zähler, Collections, Löschsperren, Idempotenztabelle, Uhren-Zuordnung, Cache-Liste | BLAKE3-256, Wert auch im Superblock |
| `log-<id>.cseg` | Segmentkopf und Frames; Art „Log“ oder „umgelagert“ | BLAKE3-128-Kette über `store_id`, `segment_id`, Offset und Inhalt |
| `idx-<id>.cseg` | Schlüssellauf oder Index-Cache | Prüfsumme oder AEAD je 4-KiB-Block |
| `keys/` | `keys.hdr`, `subjects.kdb` mit zwei Plätzen | AEAD, Epochen-Schlüssel |
| `RESERVE`, `LOCK` | Platzreserve, Verzeichnissperre | – |

- **Frame:** 64-Byte-Kopf, Records, 16-Byte-Kette. Die Kette bindet den Kopf und die `XXH3-64`-Werte der enthaltenen Records, nicht deren Rumpfbytes (`D-209`): Der Ein-Schreiber-Commit-Thread rechnet damit keinen Durchlauf mehr über die Nutzbytes. Der Kopf trägt `durable_seq`, die höchste beim Schreiben bereits bestätigte `CommitSeq`. Eine Gruppe endet an einer 4-KiB-Grenze; bestätigte Seiten werden nie überschrieben (`INV-LOG-1`).
- **Record:** Einheit des Lesens und Verschlüsselns. Der 104-Byte-Kopf nennt `CommitSeq`, Collection, Generation, `subject_id`, Quelle, `dek_id`, Boot-Epoche (`u64`), Boot-Zeit, `index_key_hash` (`BLAKE3-128`), `XXH3-64` (Seed `store_id ‖ segment_id`, **adressunabhängig**, daher vom Aufrufer vorberechenbar und bei Umlagerung unverändert übertragbar, `D-209`) und in Art-2-Segmenten den keyed `BLAKE3-128`-Record-MAC (`M_rec`, adressgebunden). Fachfelder wie Vertrauen oder Gültigkeitszeit bleiben `_ctx.`-Metadaten.
- **Schlüssel im Index:** Dokumentschlüssel stehen nur als keyed BLAKE3-128. Der Klartext liegt ausschließlich im Record.
- **Versionierung:** Unbekannte `incompat_flags` oder Pflichteinträge im Checkpoint führen zu `UnsupportedStoreVersion`. Nach Ende von Welle 1 ändert sich ein Feld nur mit neuer Formatnummer, ab Release 1.0 gilt Migrationspflicht.

### 5.4 Schreiben, Gruppen und Idempotenz (Soll)

- **Schreibspuren P0–P3:** P0 wird sofort geschrieben (oder mit optionalem `p0_coalesce_us`-Fenster / Überschreiben im Ring für `Latest-Value-Register`). P1 bis P3 werden höchstens `GROUP_WINDOW_US_MAX = 250` **Mikrosekunden** oder bis 16 Einträge gesammelt [P]; ein Solo-Schreiber wartet `0 µs`, gesammelt wird erst ab `≥ 2` parallelen Schreibern (`D-209`). Ein Achtel jeder Gruppe ist für niedrigere Spuren reserviert [P]. Eine volle Spur lehnt sofort ab.
- **Ein `fdatasync` je Gruppe.** Segmente sind vorab genullt und werden nie wiederverwendet, weil alte Bytes sonst eine Löschung überleben würden.
- **Reihenfolge:** `fdatasync` → `confirmed_seq` → Zeigertabelle → `visible_seq` → Antwort (`INV-LOG-3`); schweres Index-Apply (`CommitApplier`) läuft entkoppelt über den `ComputePool`.
- **Ergebnis:** `Committed`, `Rejected` (sicher nicht geschrieben) oder `DurabilityOutcomeUnknown`. Im dritten Fall ist die Wiederholung nur mit demselben `IdempotencyKey` zulässig. Der Store merkt sich 65.536 Schlüssel (`Micro` 16.384) und lehnt ältere ab, statt doppelt zu schreiben (`INV-IDEM-1`).
- **Nebenläufige Änderungen:** Dokument-OCC (`ExpectedVersion::{Any, Absent, Exactly(KeyVersion)}`, `KeyVersion(NonZeroU64)`) und Konsolidierungs-OCC (`base_seq`). Kein 2PC, kein SSI, kein `TxBuffer`.
- **Schreibverstärkung & Messung (`D-208`):** Jedes `fdatasync` schreibt im Format-9-Log mindestens eine volle 4-KiB-Seite (`IO_ALIGN = 4_096 [F]`, wahrt `INV-LOG-1`). Deshalb ist Sammeln (`upsert_batch`, `B-751`) Pflicht; der aktive WAL-Schreibmodus (`pwrite + fdatasync` gepuffert + `POSIX_FADV_DONTNEED` nach Versiegelung vs. `O_DIRECT | pwritev2(RWF_DSYNC)` auf 4-KiB-Grenzen) sowie Vorabnullung vs. `fallocate` (`M1`-Kippbedingung) werden durch `EXP-1`/`EXP-2`/`M5` entschieden (`D-207`, `D-208`). WA wird ausschließlich über `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD bewertet (nicht über `/proc/self/io write_bytes` allein). Ziel bei Dokumentlast: ≤ 3,5× (`Edge`, `Standard`), ≤ 4× (`Micro`) [P].

### 5.5 Öffnen, Log-Ende und Fehlerzustand (Soll, `D-183`, `D-199`)

- **Öffnen:** Superblock → Checkpoint → gesamte Log-Kette ab dem Nachspielpunkt auflösen, prüfen und nachspielen → erst danach überzählige unveröffentlichte Dateien entfernen → Löschsperren → `fdatasync` → sichtbar. Vor dem ersten neuen Commit wird der Superblock als „in Betrieb“ markiert. Fehlt ein Log-Segment (auch hinter dem letzten Checkpoint), scheitert das Öffnen mit Dateinamen. Fehlt ein Schlüssellauf, entsteht er aus dem Log.
- **Log-Ende ohne Wahlmöglichkeit:** Trägt ein späterer Frame eine `durable_seq` ab der gesuchten `CommitSeq`, nennt ein aktiviertes Folgesegment eine andere Kette oder hat ein Segment einen non-zero-Kopf mit ungültigem `H`, sind bestätigte Daten beschädigt, und das Öffnen scheitert (`LogCorruption`, `INV-LOG-2`). Als nicht aktiviert gilt nur ein Segment, dessen erste zwei Seiten komplett genullt sind ohne Folgesegment. Sonst ist es ein nie bestätigter Abriss; der Store schließt das Segment dort, beginnt ein neues und meldet den Vorgang im `OpenReport`.
- **Nach einem Sync-Fehler (`fsyncgate`):** kein zweiter Versuch. Der Store ist `Poisoned`, Schreiben ist gesperrt, Lesen bis `confirmed_seq` bleibt möglich. Wieder schreibbar wird er nur durch kaltes Neuladen: alle Handles schließen, RAM verwerfen, Log-Ende mit `O_DIRECT` lesen, neues Segment beginnen.
- **Herunterfahren (`prepare_shutdown(budget) -> ShutdownReport`):** Hintergrundarbeit abbrechen → Annahme schließen, P0 zuerst leeren → letzte Gruppe sichern → Checkpoint, wenn das Budget reicht → Superblock als sauber geschlossen markieren.

### 5.6 Umlagern, Flash-Schutz und voller Datenträger (Soll, `D-201`)

- **Umlagern statt Verdichten:** Ein Segment wird umgeschrieben, wenn mindestens die Hälfte seiner Bytes tot ist [P] oder sein Löschtermin erreicht ist. Das Wert-Chiffrat wird unverändert (ohne `Subject-DEK`) kopiert; dank `index_key_hash` im Record-Kopf wird der Schlüsselindex aktualisiert und der Kopf am Zielort mit neuem `M_rec` gesichert. `X` bleibt unverändert, weil sein Seed seit `D-209` adressunabhängig ist (`store_id ‖ segment_id`); die Umlagerung rechnet es nicht neu. Sie braucht keinen Subjekt-DEK, aber den **Store-DEK** für `M_rec` — ohne ihn bricht sie fail-closed ab und setzt beim nächsten Öffnen fort. Es gibt nur diesen einen Aufräumweg.
- **Löschfrist:** Zurückgezogene Daten sind nach 24 Stunden (`Regulated`) oder 7 Tagen (sonst) physisch entfernt [P] (`INV-DELETE-5`).
- **`INV-ENOSPC-1`:** Keine Datei wird größer als `MAX_FILE_BYTES`. Die beim Öffnen angelegte `RESERVE` deckt den größten Löschschritt, sodass `erase` auch bei 100 % Füllstand gelingt. Btrfs, ZFS, FAT, Netzwerk- und FUSE-Dateisysteme werden abgelehnt; nur `Standard` kennt die ausdrückliche Ausnahme `allow_cow_fs` ohne diese Zusage.
- **Flash und Energie:** Zähler für physisch geschriebene Bytes, Alarmgrenzen und Tagesbudget je Profil (§2.5), I/O-Grenze für Hintergrundarbeit, Pause unter `battery_low = 15 %` [P].
- **Rückstau (`PressureMonitor`):** `Normal` → `Elevated` (100 wartende Commits: Reflexion pausieren, P3 verwerfen) → `Critical` (500: Suche auf BM25 reduzieren, nur P0 und P1 annehmen, Alarm).

### 5.7 Lesepfad und RAM-Budget (`D-196`, `D-201`)

1. **`O_DIRECT` für versiegelte Dateien**, 4-KiB-ausgerichtet, über einen S3-FIFO-Cache mit **128-Byte-`CachePadded`-Shards** und lokalen `hits`/`misses`-Zählern (beseitigt False-Sharing bei 32 Threads, `D-208`). Streaming/Compaction nutzt Linux-6.14-`RWF_DONTCACHE` (wo verfügbar); Top-`3·k`-Rerank liest mit QD4-Batch-Prefetch. Das aktive Log wird nach dem Versiegeln per `POSIX_FADV_DONTNEED` aus dem Page Cache entfernt. Ohne `O_DIRECT`-Unterstützung (Test-Dateisystem) folgt ein gemeldeter Rückfall auf `pread`.
2. **`mmap` gibt es nicht**, auch nicht als Schalter. Kein `io_uring`.
3. **Lesen ohne Sperre (`INV-VIEW-2`):** Ein `Snapshot` hält einen Zeiger auf die Sicht und lebt höchstens 30 s [P]. Die Sicht trägt **alles**, was ein Lesevorgang braucht (Sichtbarkeits-`CommitSeq`, Generationen, Zeigertabelle, Schlüsselläufe, Datei-Handles); ein Leser berührt danach keinen weiteren gemeinsam veränderlichen Zustand. Die Zeigertabelle ist strukturteilend, sodass eine Publikation `O(k · log32 n)` kostet statt `O(n)`. Das Löschgate ist davon ausgenommen und wird je Zugriff live geprüft, damit `erase` auch laufende Snapshots sofort erfasst (`INV-DELETE-2`). Bereichsabfragen laufen über einen leihenden Zero-Copy-`ScanCursor` ohne Sammelgrenze (`≤ 80 µs`, 0 Allokationen); Vollscans und Byteprüfung lesen in Plattenreihenfolge.
4. **Vektoren:** Im RAM liegen nur SQ8-Codes, Parameter und Graphtopologie (**56,5 MiB real** bei 100.000 × 384 d: 38,1 MiB SQ8 + ~18,4 MiB HNSW-Topologie `m = 16`, passt in die `Edge`-Kappe von 72 MiB, `D-208`). `f32` wird für die Top-`3·k` aus dem Record gelesen; derselbe Lesevorgang liefert den Anzeigetext.
5. **Budget als Typ:** Große Puffer entstehen nur gegen eine Reservierung im `BudgetLedger`. Die Summe aller Teilbudgets bleibt ≤ 0,88 · `max_ram_mb`; ab 80 % schrumpft der Cache und die Reflexion pausiert.
6. **`contextra doctor`** prüft `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/fua`, den Schreibcache des Geräts und die echte `fsync`-Latenz (Warnung unter 20 µs).

### 5.8 Übergang

1. **Werkzeuge (S0):** Benchmarks verweigern Medien ohne echten `fsync`, `storebench` wird korrigiert, ein Absturz-Testrahmen mit LazyFS entsteht.
2. **Abnahme (S1):** Der heutige Kern durchläuft auf einem festen Commit sechs Prüfungen (`D-207` Abschnitt 1.5): Tests und Loom, Sanitizer, Absturz, 10 × 100.000 Dokumente, Schreibverstärkung (< 6×), physisches Löschen. Parallel beginnt die Arbeit an RAM und Laden der Indizes; sie ist auf beiden Wegen nötig.
3. **Entscheidung:** Besteht der Kern, wird er gehärtet und trägt Release 1.0. Treten zwei strukturelle Defekte auf oder verfehlt er Schreibverstärkung **und** Löschkosten, folgt der Neubau in vier Wellen.

Bis zur Entscheidung entsteht kein Code für Format 9. Ein Release enthält nie beide Kerne.

**Reihenfolge der Umsetzung (verbindlich; Einzelheiten je Aufgabe in der `BACKLOG.md` des Crates).** Die Abnahme stützt sich auf Messwerte, und die Messwerkzeuge sind noch nicht messbereit. Daraus folgt eine feste Kette, die nicht umgangen wird:

1. **Messhygiene** (`B-1071`, `benchmarks/contextra-bench`): `HdrHistogram` mit Coordinated-Omission-Korrektur im Last-Harness und `POSIX_FADV_DONTNEED` vor Kaltläufen. Ohne beides sind p99-Werte systematisch zu gut und „Kaltstart" keine Kaltmessung. `B-1071` ist der einzige startbare Eintrag seines Crates und blockiert alle folgenden Punkte.
2. **Messungen** `M1` (`B-1060`, Schreibverstärkung über `/sys/block/*/stat` und cgroup v2, nie `/proc/self/io` allein), `M3` (`B-1061`), `M4` (`B-1062`), `M7` (`B-1063`), `M5`/`EXP-3` (`B-1064`) sowie der R1-Lauf (`B-34`).
3. **Abnahme** `B-539` mit `AB-1`…`AB-6` (`D-207` Abschnitt 1.5) auf einem festen Commit.
4. **Entscheidung** nach `D-207` Abschnitt 1.5: Härten (`S2a`) oder Neubau in vier Wellen (`S2b`, `kern9`).

Parallel und formatunabhängig laufen die Spur-A-Arbeiten (`D-208`): `B-43e` (Clean Open), `B-50b` (eigener `ComputePool` statt `rayon`-in-`tokio`; ohne die Einzelaufrufer-Baseline aus `B-712` nicht abnehmbar), `B-546`, `B-547`, `B-549` sowie `B-55b` und `B-548`. Sie sind auf beiden Wegen nötig und warten deshalb nicht auf die Entscheidung.

### 5.9 Kanonische Verträge des Zielkerns (`D-209`, verbindlich für alle Crates)

Diese vier Verträge sind die **einzige** Quelle für Fragen zu Lesepfad, Commit-Annahme, Prüfsummen und Profilkennung. Backlog-Einträge, Entscheidungen und Entwürfe verweisen auf sie, statt sie zu wiederholen. Wer abweicht, ändert zuerst diesen Abschnitt (`D-181`).

1. **Sichtvollständigkeit und Sichtkosten (`INV-VIEW-2`).** Die publizierte Sicht trägt Sichtbarkeits-`CommitSeq`, Generationen, Zeigertabelle, Schlüsselläufe und Datei-Handles. Ein Leser berührt nach dem atomaren Laden keinen weiteren gemeinsam veränderlichen Zustand — deshalb braucht der Lesepfad **kein** Lock und **keinen** Retry. Die Zeigertabelle ist strukturteilend (Pfadkopie, Verzweigungsgrad 32): Eine Publikation kostet `O(k · log32 n)`, niemals `O(n)`. Ein Voll-Clone je Commit wäre der Bruch dieses Vertrags, ein geteilter veränderlicher Zustand ebenso.
2. **Löschen wirkt sofort (`INV-DELETE-2`).** Das Löschgate liegt **nicht** in der unveränderlichen Sicht, sondern wird bei jedem Zugriff live geprüft (eine `Relaxed`-Atomic-Last im Schnellpfad). Ein in die Sicht eingefrorenes Gate würde bis zu `SNAPSHOT_LEASE_SECS` gelöschte Daten weiter ausliefern. Die in der Sicht mitgeführte Gate-Epoche ist ausschließlich Hinweis für die Cache-Invalidierung.
3. **Commit-Annahme ist nicht-blockierend.** Sowohl die Store-API als auch der Port nehmen Commits an, ohne auf Dauerhaftigkeit zu warten, und geben ein Ticket zurück (`CommitTicket` bzw. portseitig `CommitHandle`), das erst durch Warten oder `Future`-Abschluss zur Dauerhaftigkeitszusage wird. Eine blockierende Bequemlichkeitsform ist zulässig, aber auf Verwaltungs- und CLI-Pfade beschränkt; Index-Schichten in Ring 3 dürfen sie auf dem `ComputePool` nicht aufrufen (`INV-ASYNC-1`, Gate in `tests/arch`).
4. **Prüfsummen belasten den Commit-Thread nicht.** `XXH3-64` je Record nutzt einen adressunabhängigen Seed (`store_id ‖ segment_id`) und wird vom **Aufrufer-Thread** beim Kodieren berechnet; die Frame-Kette bindet den Frame-Kopf und die fertigen `XXH3-64`-Werte, nicht die Rumpfbytes. Der Ein-Schreiber-Commit-Thread führt damit keinen Durchlauf über die Nutzbytes aus. Rumpfschutz leisten bei Verschlüsselung das AEAD-Tag samt Key-Commitment und `M_rec`; ohne Verschlüsselung bleibt `XXH3-64` wie bisher reiner Korruptionsschutz, und untergeschobene Fremddateien fängt der Segmentkopf-Hash über die `store_id`.

**Dateinamen (`D-207` Abschnitt 3.6, bestätigt).** Zwei Präfixe: `log-<id>.cseg` trägt Wertlog und Umlagerung (Arten 1/2), `idx-<id>.cseg` Schlüsselläufe und Index-Caches (Arten 3/4). Nur so trennt ein Verzeichnis-Listing beim Öffnen Wahrheit von ableitbarem Cache, **ohne jede Datei zu öffnen** — Voraussetzung für Clean-Open `≤ 15 ms`. Die `kind`-Angabe im Segmentkopf bleibt die verbindliche Prüfung; ein Widerspruch zwischen Präfix und `kind` ist fail-closed.

**Profilkennung.** Der persistierte Zahlwert des Profils (`1 = Micro`, `2 = Edge`, `3 = Standard`, `4 = Regulated`) wird ausschließlich über eine ausdrückliche Abbildung geschrieben und gelesen, nie über `as u32`: Die Variantenreihenfolge von `DeploymentProfile` beginnt heute mit `Standard`, und das Einfügen von `Micro` verschiebt jede implizite Diskriminante.

---

## 6. Hybrid-Retrieval, Pre-Scope, Kalibrierung und Ingest (`D-195`, `D-202`)

Jedes Signal ist einzeln abschaltbar; **BM25-only** ist ein vollwertiger, durch `--no-default-features` verifizierter Betriebsmodus.

### 6.1 Normative Hybrid-Suchpipeline (`INV-SEARCH-1..3`, `D-202`)

1. `k ← min(k, MAX_SEARCH_K)` (`MAX_SEARCH_K = 1.000` [F]).
2. **Snapshot-Pin (`INV-SEARCH-1`, `D-208`):** Ein einheitlicher `CommitSeq` für alle Signale über `acquire_consistent_snapshot()` (`ViewSlot { current, previous }` + Retry-Fallback bei ≥ 2 Cutovern für `build_scope()`, `explain()` und `get()`); Budget-/Deadline-Prüfung startet sofort (Ablauf in Vorphase ⇒ `seq = CommitSeq(0)`, `hits = []`, `deadline_hit = true`, `DegradedSignal::Scope`).
3. **Pre-Scope (`INV-SEARCH-3`, vor jeder Signalausführung):** Einmalige Berechnung der gültigen Slot-Menge als `RoaringBitmap`:
   $$\text{allowed} = \text{VisTable}(\text{seq}) \setminus \text{ErasureGate} \setminus \text{Superseded} \cap \text{MetadataIndex}(\Phi) \cap \text{TimeWindow} \cap \text{ValidityWindow} \cap \text{MemoryType} \cap \text{TrustMin} \cap \text{Scope}$$
   Mandanten-, Scope-, Taint- und Löschprüfungen entfallen niemals aus Zeitgründen.
4. **Parallele Signale auf `ComputePool` (mit kooperativem `DeadlineGuard`, Stride 64):**
   - **Vektorsignal (bei Query-Vektor ≠ 0):**
     - **SIMD & Cross-ISA (`D-208`):** ARM64-NEON (`sdot`/`udot` ARMv8.2+, `vmull_u8` ARMv8.0) und AVX2/VNNI 4-Vektor-Batch-Kerne (`u8 × i8`), L2-Normalisierung beim Insert (Cosine ohne `sqrt()`), branchlose SIMD-Finite-Prüfung (`0x7F80_0000`). Bit-exakte `i32`-Akkumulation im SQ8-Bulk-Scan + FMA-freie `f64`-Reduktion im Top-`3·k`-Rescoring sichern bit-identische Rankings über x86_64 und ARM64.
     - **Exakter SQ8-Crossover:** Für `|allowed| ≤ EXACT_SQ8_SCAN_THRESHOLD` (`5.000` Slots [P]) exakter SQ8-SIMD-Scan über `allowed` + `f32`-Nachbewertung der Top-`3·k` aus dem Log-Record (kein Verlust durch Graph-Fragmentierung). In L1 auf eMMC entfällt die Nachbewertung [P].
     - **Darüber (segmentiertes HNSW, `D-208`):** Unveränderliche Base-/Delta-Segmente (Tiered 4k–32k) + kleiner Flat-Tail (`≤ 4.096`) statt Voll-Rebuild; deterministischer, Lock-freier Batch-Parallel-Build (ParlayANN-Muster), Software-Prefetch, `Patience`-Early-Stop, verpflichtendes `calibrate_ef()` (`RECALL_EF_FLOOR = 128` [P]). `Edge` nutzt **ACORN-1** (HNSW `m = 16`, 2-Hop-Expansion zur Suchzeit, 0 RAM-Aufschlag); `Standard`/`Regulated` optional **ACORN-γ** (fester Build-Time-Parameter `γ = 2, M_β = 32`). Kein Query-Time-`gamma` in `ScopeConstraint`.
     - Vektor-Löschung mit Nachbarschaftsreparatur (`INV-VEC-DEL-1`), zweiphasiger Rebuild ab 10 % Tombstones [P], `NaN`/`±∞`/Nullvektor-Ablehnung.
   - **Textsignal (`contextra-text`):** BM25 (`k1 = 1,5`, `b = 0,75` [F]) + Block-Max-WAND (ergebnisgleich zu erschöpfend, Tie-Break `DocId`) + `search_stoppable` auf `allowed`. Deutscher Analyzer (`ß→ss`, Umlautfaltung, Komposita-Zerlegung, Kennungs-Tokenizer für Seriennummern/Frame-Namen); Fachwortschätze (`legal`/`medical`) hinter Feature `domain-vocabs` (`D-195`).
   - **Relations-/Graph-Signal (Release 1.1, §7.1):** Anker aus Anfrage oder Top-Text-/Vektortreffern; bei fehlenden Ankern `DegradedSignal` (`graph:no_anchor`), nie still.
5. **Fusion (auf `3·k` Kandidaten, Kürzung auf `k` erst danach):** Weighted RRF (`RRF_K = 60` [F]) sowie `FusionMode::Convex` (normalisierte Rohscores, `D-208`). **Ist im Code:** Vektor `1,0`, Text `0,65`, drittes Signal `0,35`. Zielkandidat Text `0,65` / Vektor `0,35` [P]; umgestellt wird erst nach Recall-Messung (`D-206`, `B-102`). Jeder Treffer trägt `SignalContribution{raw_score, rank, rrf_contribution}`. Ab Release 1.1 optional `DiBuD` (G3-Gate: ≥ 99 % Top-10-Gleichheit bei ≥ 30 % weniger Zugriffen).
6. **Optionaler Reranker (Release 1.1, Default aus, nie in `Micro`):** Anytime-Cross-Encoder mit Deadline.
7. **Rohfeature-Kalibrierung & Abstention (Release 1.1, `D-202`):** Operiert zwingend auf vornormalisierten **Rohsignal-Features** (`top1_cosine_sim`, `top1_bm25_len_norm`, `margin_top1_top2`, `multi_signal_overlap`, optional `rerank_logit`) — **niemals** auf RRF-Rangscores. Release 1.1: statische Split-Conformal-/Platt-/PAVA-Kalibrierung (`τ_abstain = 0,35` [P]; Gate: `ECE ≤ 0,05`, `AUROC ≥ 0,80`, Falschablehnung ≤ 5 %). Online-ACI folgt erst in Release 1.2 auf ausgereiften Feedback-Kohorten.
8. **Packer (`recall`) & Prompt-Injection-Rahmung (`D-177`):** `chars_per_token = 2,5` [F], präfixstabile Anordnung (Regeln zuerst), inhaltsgebundene Marke `hex16(BLAKE3-keyed(install_key, Blocktext))`. Treffer sind stets untrusted Daten.

### 6.2 Ingest und Lokale Inferenz (`D-156`, `D-195`)

- **Chunker (`contextra-ingest`):** Einzige Zerlegungslogik (Ziel 150–250 Wörter [P], Codeblöcke/Tabellen ungetrennt). Office-/E-Mail-Extraktoren (DOCX, PDF, RTF, LaTeX, E-Mail) liegen hinter Feature `ingest-office` (im B2B-CLI an, in Robotik-Builds abwählbar). Für Roboterbeobachtungen ist die Beobachtung selbst der Chunk.
- **Lokale Inferenz & Embedding-Lizenz-Policy (`contextra-infer-http`, `D-208`):** Ausschließlich `localhost` oder Unix-Socket (`INV-EGRESS-1`), Timeouts `5 s` Connect / `30 s` Request / max. 3 Retries [F]. Modellfingerabdruck wird atomar zusammen mit `CreateCollection` in einem Frame gebunden (`ModelMismatch` bei Abweichung); Modellwechsel atomar über neue `GenerationId`. **Lizenz-Policy für B2B:** Nicht-kommerzielle Modelle (CC-BY-NC wie `jina-embeddings-v3`/`v5`) sind in Produkt-Presets ausgeschlossen; Referenzmodelle sind MIT/Apache-2.0 (`multilingual-e5-small`/`nomic-embed-text-v2` auf R0, `Qwen3-Embedding-0.6B`/`BGE-M3` auf R2/R1). Voll-PLAID im Edge-RAM ist verworfen.

---

## 7. Weltmodell (Relationen & Graph) und Deterministische Kognition (Release 1.1, `D-200`, `D-202`, `D-203`)

### 7.1 Vertikale Verschmelzung: `_ctx.relations` + `contextra-graph`

Statt zweier konkurrierender Graph-Systeme verschmilzt Contextra zwei komplementäre Ebenen über dieselbe Persistenz- und Lösch-Naht (`D-202`):
- **Ebene 1 — Engine-native Relationen (`_ctx.relations` in `contextra-engine`, im Arbeitsbaum angelegt):** Chunk-gebundene Entitäten, gerichtete Relationen, Hyperkanten (2–64 Teilnehmer, `MAX_HYPEREDGE_PARTICIPANTS = 64` [F]), bitemporales `TimeScope` (`valid_at_ms`/`known_at_ms`), `derived_from`-Lineage und flussbasiertes PathRAG (`find_paths`). Persistenz in `ChunkRecord.metadata` (`D-205`) + In-Memory-`RelationIndex` (`RoaringBitmap` über `EngineApplier`) garantiert automatische Crash-Atomarität. **Pflicht vor Produktfreigabe (Naht 3):** `RelationIndex` MUSS `ErasureLayer` + `LayerScanner` implementieren, `LayerWitness` ausstellen und die vollständige `contextra-testkit`-Suite `c1`–`c7` bestehen.
- **Ebene 2 — Scale-up-CSR-Backend (`contextra-graph`, Feature `graph`, Default aus bis G3):** Für große Graphen (≥ 100k Kanten) beschleunigt `CsrGraph` (nach Umstellung von `ahash` auf `DetMap`, `B-44`) mit RCU-Delta-Compaction (~16 B/Kante, ~24 B/Knoten):
  - **Gewichtetes Forward-Push-PPR (`D-202`):** Kostenbasierte Wahl gegen Power-Iteration; korrigierte Abbruchbedingung `r(u) / max(out_weight_sum(u), ε_w) > ε` mit expliziter Dangling-Node-Behandlung und `hyperedge_decay = 0,8` [P].
  - **Provenienz-Refcounts (`D-202`):** Jede `Entity` führt `provenance_docs: BTreeSet<DocId>` und wird erst bei leerer Menge oder explizitem `erase_subject` entfernt (`INV-GRAPH-DEL-1`).
  - **Lokale Löschkaskade (`INV-GRAPH-LOCAL-1`):** Bis 1.000 betroffene Hyperkanten synchron, Rest über persistente Queue (≤ 1.000/Tick).
  - **Extraktion & Pflege:** Regelbasierter deterministischer Extraktor (`LOCATED_IN`, `PLACED`, `USED_FOR`, `CAUSED_BY`, `PRECEDES`, `PART_OF`, `OWNED_BY`, `CO_OCCURS`, `CONTRADICTS`, `SUPERSEDES`; **in `Regulated` standardmäßig aus**), Leiden-Communities, Konnektivitäts-Vorschlagskanten (`φ < 1,5`), Kantenverstärkung (`hebb`/`pher` mit `[0, 1]`-Klemmen in der Reflexionsebene).
  - **Widersprüche:** `CONTRADICTS` löscht nie; `Perceived` überschreibt nie `Verified`/`HumanProvided` (`INV-ROB-4`); Weltveränderung schließt `business_valid_to` der alten Aussage und öffnet ein neues Fenster.

### 7.2 Domänenmodell, Habituation, Vergessen und Konsolidierung

- **Gedächtnistypen & Vergessen (`D-202`):** `Episodic` (Exponential, `h = 10.000` Commits [P]), `Semantic` (kein Zerfall), `Procedural` (korrigierter `StepFloor`: `max(0,5, 0,5^(elapsed / h_proc))` gdw. `access_count >= 50`, sonst `0,5^(elapsed / h_proc)`), `Working` (Exponential `h = 500`, TTL `50.000`). `DECAY_DELETE_THRESHOLD = 0,05` [F]. Adaptiver Zerfall (1.1, Feature `adaptive-decay`) skaliert `h_i` nach `importance` und Nutzung. `pinned`, `RetentionPin` (`INV-ROB-7`) und `HumanProvided` mit `importance >= 0,8` verfallen nicht.
- **Zulassung & Clean-Room-Habituation (`D-200`):** Priorität (`P0 > P1 > P2 > P3`) → Token-Bucket-Ratenlimit je `source_id` → exakte Deduplikation (`BLAKE3(text ‖ place_id ‖ source_id)` → `repeat_count += 1`) → **Habituation** (Clean-Room, Feature `habituation`, aus in `Micro`: `max_cosine >= 0,97` innerhalb `T_habit = 60 s` auf `boottime_ns` schreibt Eintrag fort statt neu anzulegen) → Wichtigkeits-Scoring → Batching (P2/P3).
- **Konsolidierung (Schlafzyklus, 1.1, `D-203`):** Auslöser bei Leerlauf + Akku ≥ 50 % (oder > 5.000 Episoden / Missionsende), unterbrechbar (`INV-ROB-6`), optimistische Sitzung (`base_seq`).
  - **Stufe 1 (deterministisch):** Nachbarschafts-Clustering (`θ_cons = 0,90` [P]) + **Transitivity Veto** (alle Paare `sim >= 0,80` [P]) → extraktiver Zusammenfassungsknoten (`Semantic`) mit `derived_from: BTreeSet<DocId>`.
  - **Art.-17-Ableitungskaskade (EDPB Opinion 28/2024):** Bei `erase` einer Quelle greift als sicherer **Default** die sofortige Sperrung (`Gated`) und **physische Löschung aller transitiven Ableitungen** (konsistent mit `_ctx.relations`). Eine deterministische Neuberechnung von Stufe-1-Zentroiden aus verbleibenden Quellen läuft ausschließlich als optionaler, nachgelagerter Hintergrund-Job *nach* abgeschlossener Löschung.
  - **Stufe 2 (generativ, Release 1.2, nur `Standard`/`Regulated`):** Pflicht-Grounding-Prüfung (`GroundingValidator`); bei Fehlschlag bleibt Stufe 1.
- **Arbeitskontext & Checkpoints (1.1):** `ClmScratchpad` (gepinnter Basiskontext + flüchtiges RAM-Scratchpad mit `ZeroizeOnDrop` + Auditkette `INV-CLM-1`), unterbrechbare Missionsschleife mit `dlq:`-Dead-Letter-Queue und RAII-Budget-Reservierung. `contextra-checkpoint` wird erst nach Implementierung der Tombstone-Restore-Sperre (`E-9`) und `WitnessLayer::Checkpoints` freigegeben.

---

## 8. Physical-AI-Laufzeit, C-ABI, ROS-2 und Schatten-Adaptivität (`D-186`..`D-190`, `D-198`, `D-204`)

### 8.1 Latenzklassen und Viersäulen-Thread-Topologie (`D-198`, `D-204`)

| Klasse | Zweck | Zielbudget [P] | Contextra-Beteiligung |
| --- | --- | --- | --- |
| **L0 Reflex** | Sicherheitsstopp, Regelkreis | `≤ 1 ms` | **Nein. Niemals (`INV-ROB-1`).** |
| **L1 Schnellabruf** | „Wo liegt X?“, Aufgabenkontext | `≤ 20 ms` | Nur Text/SQ8-Cache, eigener `L1_PERMIT` |
| **L2 Deliberation** | Planung, Dialog, Ursachenanalyse | `≤ 100–500 ms` | Volle Hybridsuche, eigener `L2_PERMIT` |
| **L3 Reflexion** | Decay, Konsolidierung, Compaction | Minuten, unterbrechbar | Hintergrund, gedrosselt (`INV-ROB-6`) |

**Verbindliche Viersäulen-Topologie:**
1. **Steuerebenen-Ingest (`try_observe`):** Vorallokierter, lock- und allokationsfreier Ringpuffer (`rtrb`-SPSC-Stripes + P0-Coalescing) zwischen isolierten L0-`PREEMPT_RT`-Kernen (`isolcpus`/`nohz_full`) und Contextra-Housekeeping-Kernen ohne Tokio-Betretung (`p99,9 ≤ 50 µs` auf R1/R2 bzw. `≤ 100 µs` auf R0, 0 Allokationen, `D-208`). Vorab reserviert am `BudgetLedger` (≤ 8 MiB Startwert). `cyclictest`-Jitter-Gate unter Last: Max `≤ 150 µs` (R2) / `≤ 250 µs` (R0).
2. **Interne Tokio-I/O-Runtime:** Im Handle gekapselt (`1 / 2 / 4` Worker in `Micro / Edge / Standard+Regulated`) nur für Leerungs-Task, Fristen und lokale HTTP-Embedder. Der Store bringt ab dem neuen Kern zwei eigene Threads mit (Commit, Wartung).
3. **Getrennter `ComputePool`:** Dedizierter Thread-Pool mit getrennten Semaphoren (`L1_PERMITS` vs. `L2_PERMITS`) über `tokio::sync::oneshot`. Kein Tokio-Worker rechnet Suche; kein Compute-Thread ruft `block_on` auf (`D-198`, `B-50b`).
4. **Kooperatives `DeadlineGuard`:** Alle Suchschleifen prüfen alle `DEADLINE_CHECK_STRIDE = 64` [P] Schritte gegen `CLOCK_BOOTTIME` und liefern Anytime-Ergebnisse (`deadline_hit`, `underfilled`, `degraded_signals`).

### 8.2 P0-Coalescing, Beobachtungen und Monotones Zeitmodell (`D-187`, `D-188`, `D-202`, `D-204`)

- **Auflösung `INV-ROB-2` vs. `INV-ROB-9` (`D-187`, `D-204`):** Die reservierte P0-Hälfte (`P0_QUEUE_RATIO = 0.5`, 4 MiB von 8 MiB; Rest: P1 1,5 MiB, P2 1,5 MiB, P3 1 MiB) koalesziert identische P0-Störungsfluten je `(source_id, event_code)` (`repeat_count += 1`, `last_seen_ns`). Bei Sättigung durch *distinkte* P0-Ereignisse blockiert `try_observe` niemals, sondern liefert sofort `Rejected(ObserveRejectReason::P0Overflow)` (C-ABI: `CTX_ERR_P0_OVERFLOW`), zählt `p0_dropped_total` und löst einen lock-freien Alarm aus.
- **`Accepted(ObserveTicket)`** bedeutet RAM-Annahme; dauerhaft ist erst `ObserveOutcome::Durable(CommitSeq)`. Der Leerungs-Task ruft niemals einen Embedder auf.
- **Zeitmodell (`D-202`, `D-207`):** Der Superblock hält `(boot_epoch: u64, last_kernel_boot_uuid: [u8; 16])` (monotoner Epochenzähler über Neustarts). Die Wanduhr ordnet und klemmt nie; ihr Vertrauensgrad steht als `WallTrust` (`Untrusted`, `Rtc`, `Synced`). `Observation` speichert unter reserviertem Präfix `_ctx.`: `{boot_epoch, boottime_ns, wall_ns: Option<i64>}` auf Basis von `CLOCK_BOOTTIME` (überlebt Suspend/Standby). `TimeIndex` im RAM (24 B/Beobachtung) mit Pflicht-Hook `TimeIndex::remap(&moved)` in `rekey_view`.
- **Deadlock-freies `erase_source` (`D-188`, `D-197`):** Queue leeren, `erased_through: CommitSeq` festhalten, deduplizierte `DocLocks`-Streifen streng aufsteigend `0..256` sperren, alle Fassungen über den Schlüsselindex bereinigen, Löschabschluss schreiben.

### 8.3 Gehärtete C-ABI (`contextra-ffi`, Release 1.1) und ROS-2-Brücke (`D-190`, `D-204`)

- **`contextra-ffi` (Ring 4, Unsafe-Insel 3, `cbindgen`-Header-Gate):** Baut ausschließlich mit `panic = "unwind"` (`[profile.release]` oder `[profile.release-ffi]`, nie `release-dist`/`release-abort`; abgesichert durch `#[cfg(panic = "abort")] compile_error!(...)`). Jede `extern "C"`-Funktion wrappt in `std::panic::catch_unwind` (setzt Handle auf `Poisoned` und liefert `CTX_ERR_PANIC`).
- **Vertragsregeln:** Alle Eingabe-Structs tragen `uint32_t struct_size`; alle Strings sind `ctx_str { const uint8_t* ptr; size_t len; }` (UTF-8 ohne NUL-Pflicht); `ctx_try_observe` trägt kein `deadline_ms`; `ctx_emergency_wipe` (sofortige Zeroize-Vernichtung aller RAM-Keys + Überschreiben/Entfernen von `keys.hdr` inkl. **sämtlicher** Slots inkl. Offline-Recovery-Slot sowie `keys/subjects.kdb` + TPM2-Handle-Eviction) ist Pflicht; `contextra_abi_version()` kodiert SemVer `(major << 22) | (minor << 12) | patch`; `ctx_close` liefert `CTX_ERR_BUSY` bei aktiven Aufrufen.
- **Externe ROS-2-Brücke (eigenes Repository):** Lifecycle-Knoten `contextra_node` mit `MultiThreadedExecutor` + getrennten `CallbackGroups`, Topic `/contextra/observations` (best-effort, begrenzte Tiefe), Services für `/contextra/recall` & `/contextra/search` sowie zwingend **ROS-2-Actions (`rclcpp_action`)** mit Progress-Feedback und Cancel-Token für `/contextra/erase_subject` und `/contextra/export`. Unterstützung für `rmw_zenoh_cpp` (inkl. 48-MiB-SHM-Puffer-Berücksichtigung in der Systemplanung).

### 8.4 Schatten-Adaptivität (`contextra-adapt`, Ring 3, Release 1.2, `D-204`)

Vollständig optional, Default aus, ≤ 2 % CPU-Budget, verpflichtender Schattenmodus (`INV-ROB-8`), harte Grenzen und automatischer Rückfall auf feste Baselines (`Cascade`):
- **Velocity-PI-Latenzregler (ersetzt defekten PID):** $\Delta u_t = k_p (e_t - e_{t-1}) + k_i \cdot e_t \cdot \Delta t$, $\text{pool}_t = \text{clamp}(\text{pool}_{t-1} + \text{round}(\Delta u_t \cdot (\text{pool}_{\max} - \text{pool}_{\min})), \text{pool}_{\min}, \text{pool}_{\max})$ mit $k_p \in [0{,}25; 0{,}40]$, $k_i \in [0{,}30; 0{,}35]$ [P], Totband $|e_t| < 0{,}03$, strukturelles Anti-Windup (`INV-PID-1`).
- **Homöostat:** Regelt p95-Latenz, RAM (`≤ 80 %`), `WA` + Tages-TBW-Cap, Gerätetemperatur, Akku (`≥ 15 %`) und WAL-Tiefe mit Totband.
- **Drift-Erkennung (JSD-CUSUM + Catoni-CUSUM, ersetzt Lyapunov-KL):** Symmetrische Jensen-Shannon-Divergenz $J_t = \text{JSD}(P_{\text{basis}} \parallel P_t) \in [0, \ln 2]$ (Laplace `1e-6`) im einseitigen CUSUM $G_t = \max(0, G_{t-1} + (J_t - J_{\text{ref}} - \delta_J)) > h_J$, kombiniert mit Catoni-CUSUM in gestufter Eskalation (`Warning` → `DriftDetected` + Rückfall auf `Cascade`).
- **Cholesky-Discounted-LinUCB & FC-TS:** Direkte `f64`-Cholesky-Faktorisierung (`d ≤ 16`, Feature-Normierung `[-1, 1]`, Discounting $A_a \leftarrow \gamma_b A_a + (1-\gamma_b)\lambda I + x x^\top$ mit $\gamma_b \in [0{,}995; 0{,}9995]$) sowie Flow-korrigiertes Thompson Sampling (`FcTsRng`). Off-Policy-Auswertung per IPS (`M = 10`, ≥ 1.000 Entscheidungen, untere 95-%-Bootstrap-CI-Grenze > 0). Optional Replicator-Gewichte (≥ 10.000 Schattenanfragen).

---

## 9. EU-Compliance, Kryptografie, Löschen und Schnittstellen (`D-191`, `D-203`)

### 9.1 Kryptografie-Architektur (`contextra-crypto`, `contextra-sys`)

- **Dreistufige Schlüsselhierarchie & getrenntes Schlüsselmedium (`D-203`, `D-207`):** `Wurzel (Argon2id / TPM2 Signed PCR Policy / KMS + Offline-Recovery-Slot) → Epochen-Schlüssel (neu je Widerruf) → Store-DEK und Subject-DEK`. **`SubjectKeyRegistry` und Widerrufsliste liegen niemals im Daten-Log oder in Index-Dateien**, sondern in einer isoliert verwalteten Schlüsseldatei mit zwei Plätzen (`keys/subjects.kdb`, optional externes KMS / TPM2-NV-Index). Beim Widerruf wird der Subject-DEK entfernt und `keys/subjects.kdb` unter neuem Epochen-Schlüssel in den anderen Platz geschrieben, sodass alte Daten-Backups/Snapshots ohne das aktuelle Schlüsselmedium unlesbar bleiben.
- **Abgeleitete Daten, Mehr-Subjekt-Dokumente & `LegalHold`-Schlüssel (`D-203`):**
  - `Subject-DEK` verschlüsselt die kanonischen Dokument-/Chunk-Payloads. Geteilte Indexstrukturen (BM25-Postings, SQ8-Codes, HNSW, `RelationIndex`) sind at-rest mit dem `Store-DEK` verschlüsselt und werden bei `erase_subject` physisch bereinigt (`Purged`, verifiziert in `verify-erased` Stufe 1).
  - Dokumente mit mehreren Betroffenen (`|subject_ids| > 1`) erhalten einen eigenen **Dokument-DEK** in `keys/subjects.kdb`, sodass `erase_subject` keinen fremden Subject-DEK tangiert.
  - Beim Setzen eines `LegalHold` werden betroffene Dokumente atomar auf einen separaten **`Hold-DEK(hold_id)`** umgeschlüsselt, sodass `erase_subject` den `Subject-DEK` für alle übrigen Daten desselben Subjekts sofort vernichten kann, ohne `LegalHold`-Beweismittel unlesbar zu machen.
- **Argon2id (RFC 9106 / OWASP):** 16-B-CSPRNG-Salt, 32-B-KEK; `Micro`: `m = 19.456 KiB (19 MiB), t = 3, p = 1`; `Edge / Standard / Regulated`: `m = 65.536 KiB (64 MiB), t = 3, p = 4`. **Ist:** `KdfParams::DEFAULT` nutzt noch `p = 1` (`B-302`).
- **AES-256-GCM-SIV:** 96-Bit-CSPRNG-Nonces, **Soll:** verschlüsselt wird je Record; AAD sind der Record-Kopf (`0..80` mit genullter `CommitSeq`) und die `store_id` (`D-207` Abschnitt 3.6.4), für Index-Blöcke `store_id ‖ segment_id ‖ Blocknummer`. Ein **32-Byte-Key-Commitment (CMT-4, BLAKE3)** über `Nonce ‖ AAD ‖ Tag` bindet jedes Chiffrat an genau einen Schlüssel. Konservative Rotation bei `AEAD_MAX_MESSAGES_PER_SUBKEY = 2^30` oder `2^36` Blöcken (1 TiB). Die Rotation des Epochen-Schlüssels erfolgt dreistufig: neuen Platz unter `KEK_{e+1}` schreiben + `fsync` → atomarer TPM-NV/KMS-Switch → erst danach alten Platz überschreiben.
- **`KeyProvider` (`D-191`):** `PassphraseProvider`, `CredentialFileProvider` (fd-geprüft gegen TOCTOU, `mode & 0o077 == 0`, nicht im `data_dir`, `SameDevicePolicy`), `CallbackKeyProvider`, `Tpm2` via TPM2 Signed PCR Policies (`systemd-pcrlock` / `systemd-creds --tpm2-public-key`) + Offline-Recovery-Slot gegen OTA-Lockout.
- **Log-Kette:** Jeder Frame trägt einen BLAKE3-128-Wert über den Vorgänger, `store_id`, `segment_id`, Offset und Inhalt, bei Verschlüsselung mit Schlüssel. Sie gilt in allen Profilen und ersetzt das früher geplante `prev_tag`-Chaining.
- **`mlock`-Vault (`D-208`):** Wiederherstellung in `contextra-sys` (`4e4d6e915`) mit selektivem Pinning ausschließlich für Schlüsselmaterial und Krypto-Scratchpads (`≤ 512 KiB`, passt sicher in `RLIMIT_MEMLOCK = 8 MiB`); niemals `mlockall` auf den gesamten Prozess.
- **Verschlüsselter Export/Import (RFC 9180 HPKE):** Envelope Encryption (`DHKEM(X25519, HKDF-SHA256)`, `HKDF-SHA256`, `AES-256-GCM`, optional Argon2id-Passphrase-Wrapping), Ed25519-signiertes Manifest; der Store-DEK verlässt das System nie. Importierte Daten starten stets mit `source_kind = Import`, `trust = Perceived` (`INV-ROB-4`).

### 9.2 Verifizierbares Löschen, Normenkonvergenz und Garantiegrenze (`D-101`, `D-197`, `D-203`)

1. **Stufen:** `Retired` (`delete`, logisch ab `CommitSeq`) → `Gated` (`erase`, sofort unsichtbar über alle Layer inkl. abgeleiteter Zusammenfassungen) → `Purged` (physische Entfernung aus allen aktiven Dateien im `data_dir` + Subject-DEK-Widerruf) bzw. **`Restricted`** (Sperrung bei gesetzlicher Aufbewahrungspflicht nach Art. 17 Abs. 3 lit. b DSGVO / DIN EN ISO/IEC 27555:2025-09).
2. **Nebenläufigkeit (`D-197`):** **Ist:** Eine Sperre je Dokument verhindert, dass ein paralleler `upsert` beim Löschen verloren geht (`2685016d9`); alle älteren Generationen werden gefunden (`6d0283b73`); der 100-Runden-Test `upsert_erase_100_rounds` ist umgesetzt (`3d5bcd4d0`, **Verifiziert**; RSS-Spitze bei 100.000 Chunks offen in `B-712`).
3. **Löschlauf (Soll, `D-207` Abschnitt 3.7.5):** Löschsatz und Sperre → Subject-DEK verwerfen → betroffene Segmente umlagern → **zwei** Checkpoints veröffentlichen → alte Dateien entfernen → prüfen → Abschluss schreiben → `Purged` melden. Ein Absturz setzt den Auftrag fort; nach `Purged` zeigt kein veröffentlichter Stand mehr auf die alten Dateien (`INV-DELETE-4`). Datendateien werden nicht überschrieben, weil das auf Flash keine Wirkung zusichert.
4. **Zweistufiges `verify-erased` (`D-203`):** (1) Strukturelle entschlüsselte Verifikation über alle aktiven Layer (Ist: `WAL`, `MemTable`, `SSTables`, `CSG2`, `Manifest`; Soll: Log, Schlüsselindex, Index-Cache, Checkpoint, Relationen/Graph, Schlüsselregister) inkl. Positiv-Kontroll-Selbsttest + (2) Rohbyte-/Canary-Pass auf aktiven Dateien in `data_dir` (Exit `0` bei 0 Treffern, Exit `7` bei Fund).
5. **Ed25519-`DeletionProof` v4:** Erstellung erst nach `Purged`/`Restricted` (`INV-DELETE-1`) **und** vollständig geleerter persistenter Graph-Löschqueue für dieses Subjekt (`pending_graph_ops(subject) == 0`; vorher bleibt Status `EraseStage::Purging`). Bindung an `LayerWitness`-Digests, kanonisches TLV, kein Klartext, in `Regulated` hardwaregebundener Signaturschlüssel (TPM2/SE), extern prüfbar via `contextra verify-proof`. Das Feld `hardware_root_backed` sagt, ob auch Flash-Reste des alten Schlüsselmediums wertlos sind.
6. **EU-Normenkonvergenz & asymmetrischer Offline-Konservatismus (DSGVO + EU AI Act Art. 12/19/26 + EU-MaschinenVO 2023/1230):**
   - Kalendarische **`RetentionClass`**: `StandardPii(max_ttl_days = 30)`, `StatutoryLog(min_retention_days: 180 / 365 / 1825)`, `LegalHold(reason_id)`.
   - **Asymmetrischer Offline-Konservatismus:** Für **Mindestfristen** (`StatutoryLog`) zählt offline nur akkumulierte `CLOCK_BOOTTIME` (konservativ: nie zu früh löschen). Für **Höchstfristen** (`StandardPii`) zählt ausgeschaltete Lagerzeit mit — daher ist für `Regulated` eine batteriegepufferte RTC oder signierter NTS-Sync Pflicht (`contextra doctor`-Gate); bei unbestätigter Wanduhr erfolgt nach Synchronisation sofortiger rückwirkender Abbau (über `boot_epoch → wall_offset`) plus `OFFLINE_PII_GRACE`: In `Regulated` 0 Tage, dort werden betroffene Daten ohne bestätigte Uhr sofort **gesperrt** statt gezeigt; sonst 7 Tage Boot-Zeit. Automatisch gelöscht wird nur bei `WallTrust ≥ Rtc`, und wenn Wanduhr und Boot-Zeit um höchstens 1 h auseinanderlaufen [P].
   - **PII-freies Compliance-Audit-Log:** HMAC-verkettet + Ed25519-Kettenkopf; enthält ausschließlich opake Ereignis-IDs, Software-/Modell-Fingerabdrücke, Policy-Entscheidungen, Konfidenzwerte und gesalzene Hash-Commitments, sodass Art.-17-Löschungen die 6-Monats- bzw. 5-Jahres-Auditkette nie brechen.
   - `LegalHold` führt zu `EraseStage::Restricted` (mit `Hold-DEK`-Umschlüsselung) und protokolliert `ErasureException::LegalHold` im `DeletionProof`.
7. **Garantiegrenze (verbindlich für alle Produkttexte, `D-101`, `D-193`):** Die Byte-Verifikation gilt ausschließlich für aktive Dateien im `data_dir`. **Nicht erfasst** sind Dateisystem-Journals (`ext4 jbd2`), Copy-on-Write-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-/eMMC-Wear-Leveling/FTL-Reserveblöcke, OS-Swap, Core-Dumps, Prozessspeicher bis zur Freigabe, externe Backups/Checkpoints und Caches externer Inferenzdienste. Diese Ebenen werden durch Subject-DEK-`CryptoShred` (NIST SP 800-88 Rev. 2, DIN EN ISO/IEC 27555:2025-09) risikoadäquat adressiert — **unter der expliziten Betriebsvoraussetzung**, dass das getrennte Schlüsselmedium (`keys/subjects.kdb` / KMS) nicht gemeinsam mit dem Daten-Backup archiviert wird.

### 9.3 Öffentliche Schnittstellen (Rust-Fassade, CLI, MCP)

- **Rust-Fassade (`crates/contextra/src/lib.rs`, `I-FAS-2` ≤ 20 Methoden auf `Contextra`, Statisch geprüft: aktuell 16 Methoden + 2 freie Funktionen):** Kernmethoden bleiben stabil; Erweiterungen laufen über geborgte Sub-Handles (`observations()`, `relations()`/`graph()`, `maintenance()`, `compliance()`).
- **CLI (`contextra`):** `ingest`, `search`, `delete` (logisches Retire; der historische 0.x-CLI-Befehl `contextra delete` für physisches Purge wird vor 1.0 sauber auf `contextra erase --stage purged` vereinheitlicht), `erase`, `verify-erased`, `verify-proof` (1.0), `export`/`import` (1.0), `doctor` (inkl. `barrier`/`fua`/`fsync`-Probe und RTC-/NTS-Prüfung in `Regulated`), `wal inspect`, `wal repair`, `eval`, `mcp`. Vollständige Exit-Codes: `0` Erfolg, `2` Input, `3` Config, `4` I/O, `5` Corruption, `6` Capacity, `7` Fund bei `verify-erased`, `8` Nachweis ungültig, `9` Deadline überschritten, `10` Policy-Verletzung (`LegalHold`/`Regulated`).
- **MCP (`contextra-mcp`, Stdio, `INV-MCP-1/2`):**
  - Lesen (Default): `contextra_search`, `contextra_recall`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_erase_status`, `contextra_erase_dry_run`.
  - Schreiben (`--allow-write`): `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`, `contextra_compact` (ab 1.1: `contextra_consolidate`).
  - Löschen (`--allow-erase` + `confirm: true`): `contextra_erase` (einheitlich mit `scope`; keine redundante `contextra_forget`-Doppelung).

---

## 10. Referenzgeräte, Verifikation und Freigabe-Gates (`D-195`, `D-204`)

### 10.1 Referenzgeräte und Plattform-Tiers

- **R0 (Micro):** Cortex-A53/A55, 1 GB RAM, 32 GB eMMC `ext4`.
- **R1 (x86_64 IPC / B2B):** 4–8 Kerne, ≥ 16 GB RAM, NVMe `ext4`.
- **R2 (Edge ARM64):** NVIDIA Jetson Orin NX 16 GB, NVMe `ext4`, JetPack 6/7.
- **Plattform-Tiers:** **Tier 1 (Pflicht-Gate 1.0/1.1):** Linux `x86_64` und Linux `aarch64`. **Tier 2 (Best-Effort bis Windows-Pilot / 1.2):** Windows `x86_64`, macOS `aarch64` (**Ungeprüft** in CI: aktuell `continue-on-error`).
- **Miri-, Sanitizer- und Messhygiene-Gate (`D-204`, `D-208`):** Miri (Stacked + Tree Borrows) läuft für Pointer-, Buffer-, Codec-, MemTable-, Bloom-, SSTable- (`InMemoryVfs`, `cfg!(miri)`-skaliert, **kein** Fake-`fsync` in `contextra-sys`), FFI-Marshaling- und Miri-fähige SIMD-Tests; für OS-Syscall-Wrapper (`contextra-sys`), `contextra-ffi` und native AVX2-/AVX-512-/NEON-Kernels treten ASan (`ASAN_OPTIONS=detect_stack_use_after_return=1:quarantine_size_mb=16:detect_leaks=1`, ohne RSS-Assertions unter ASan; deterministisches `CountingAlloc`/`dhat`) + UBSan + TSan (`chaos_power_cut` via `current_exe()`) + `strace`-`fsync`-Nachweis + reale `x86_64`/ARM64-Differenztests hinzu. **Verbindliche Benchmark-Hygiene:** `MemorySwapMax=0` (0 Swap-Seiten), `no_turbo=1`, Start `< 75 °C`, Pause `≥ 85 °C`, `INVALID ≥ 88 °C`, `n ≥ 5` (Vergleichsläufe `n ≥ 10`), `POSIX_FADV_DONTNEED`-Kaltcache, `HdrHistogram` mit Coordinated-Omission-Korrektur, `cgroup memory.current` für Vergleiche gegen SQLite sowie echte deutsche Korpora (GermanQuAD, MIRACL-de, GerDaLIR, BEIR).

### 10.2 Release-Gates (A, B, C)

#### Gate A — Release 1.0 (Verified Core & Compliance Bridge)

| # | Kriterium | Pflichtwert | Entscheidung / Backlog |
| --- | --- | --- | --- |
| A-1 | Stromausfall-Gate: Byte-Offset-Vollmatrix, Sektor-Teilmengen, LazyFS, `dm-log-writes` | 0 verlorene, 0 halbe Commits; ≥ 3.500 Bestätigungen | `D-183`, `D-207` / `B-528` |
| A-2 | Zero-Panic (`R-1`), Unsafe (`R-2`), Ring (`tests/arch`), Determinismus (`D-185`), CRA-SBOM (`R-7`) | alle grün (inkl. Rot-Probe `R-12`) | `D-185`, `D-203` / `B-44` |
| A-3 | Nebenläufiges `upsert`/`erase` & vollständige Generationen | 100 Runden ohne Verlust, 0 Reste | `D-197` / `B-535` |
| A-4 | Store-Kern nach der Entscheidung aus `D-207` Abschnitt 1.5, Lesepfad & `INV-ENOSPC-1` | AB-1 bis AB-6 entschieden; bei Neubau alter Kern entfernt und RT-01 bis RT-12 grün; `O_DIRECT` nach M5, kein `mmap`, `erase` bei 100 % Füllstand auf `ext4` grün, CoW-FS abgelehnt | `D-196`, `D-201`, `D-207` / `B-539`, `B-531`, `B-534`, `B-537` |
| A-5 | Kaltstart, RSS, Cross-ISA & SQ8-Edge-Budget | Clean Open `≤ 50 ms` (`Edge`/`Standard`, Kern `≤ 15 ms` + Index `≤ 35 ms`) / `≤ 300 ms` (`Micro`, Kaltcache), Crash-Open (10k) `≤ 500 ms`, Settle(30k) `≤ 10 s`, Search p50 (1T) `≤ 1,5 ms` bis 100k, RSS @100k×384d `≤ 220 MiB` Ziel (`≤ 250 MiB` Hard-Gate, Vektor-RAM `≤ 60 MiB`, `Edge`-Pool-Grenze `450 MiB` / `max_ram_mb 512 MiB`), ARM64-NEON-`u8` grün, Cross-ISA SHA-256 bitgleich | `D-184`, `D-195`, `D-207`, `D-208` / `B-43e`, `B-547`, `B-250`, `B-58`, `B-350`, `B-359`, `B-1062` |
| A-6 | Suche blockiert Tokio-Executor nicht (`ComputePool`) & Pre-Scope-Retrieval | Executor-Timer läuft unter Last; 100 % Recall im SQ8-Crossover | `D-198`, `D-202` / `B-50b`, `B-709` |
| A-7 | Compliance-Krypto & Löschen | Getrenntes Schlüsselmedium `keys/subjects.kdb` (`CryptoShred`), `Hold-DEK`, zweistufiges `verify-erased`, Key-Commitment, Doppel-Checkpoint vor `Purged`, Ed25519-`DeletionProof` extern prüfbar, PII-freies Audit-Log, `LegalHold`→`Restricted`, HPKE-Export, `KeyProvider` ohne Eingabe, `mlock`-Vault (`≤ 512 KiB`), Argon2id `p = 4` (`Edge+`) | `D-191`, `D-203`, `D-207`, `D-208` / `B-202`, `B-300`, `B-301`, `B-302`, `B-535` |
| A-8 | Soak & 30-Tage-Stress-Replay (`A-11a`) & Doku-Gate (`R-13`) | 10/10 `doctor` ohne Befund; 30-Tage-MCAP-/Stress-Replay ohne Regression; `docs_consistency.py` grün | `D-195`, `D-207` / `B-40` |

**Feldfreigabe (zusätzlich zu Gate A, vor dem ersten Einsatz außerhalb des Labors):** 1.000 harte Stromtrennungen auf R0 und R2 ohne verlorenen bestätigten Commit.

#### Gate B — Release 1.1 (Physical-AI-Profil, C-ABI, Weltmodell & Kognition)

| # | Kriterium | Pflichtwert | Entscheidung / Backlog |
| --- | --- | --- | --- |
| B-1 | Suchfrist unter Last (L1 ≤ 20 ms / L2 ≤ 100–500 ms auf R1/R2) | p99-Überschreitung ≤ 5 ms, Task-Auslauf ≤ 10 ms, kein L1-Rückstau | `D-186` / `B-45` |
| B-2 | `try_observe` bei blockiertem `fsync`, P0-Coalescing & `PREEMPT_RT`-Jitter | `p99,9 ≤ 50 µs` (R1/R2) / `≤ 100 µs` (R0), 0 Allokationen, Loom ohne verlorenes Ticket, `CTX_ERR_P0_OVERFLOW` bei Sättigung; `cyclictest` Max `≤ 150 µs` (R2) / `≤ 250 µs` (R0) | `D-187`, `D-204`, `D-208` / `B-46`, `B-1070` |
| B-3 | Geordnetes Herunterfahren (`prepare_shutdown`) | Hintergrundstopp zuerst, priorisierte Leerung im Budget, 0 hängende Tickets | `D-199`, `D-201` / `B-46` |
| B-4 | Zeitordnung (`boot_epoch`, `CLOCK_BOOTTIME`) & `erase_source` | Reihenfolge stabil über Suspend/Reboot/±10a; 0 Byte-Reste unter parallelem Ingest | `D-188`, `D-202` / `B-47` |
| B-5 | C-ABI (`contextra-ffi`) & ROS-2-Actions | ASan/LSan/UBSan grün, `[profile.release-ffi]` (`panic = "unwind"` + Compile-Gate), 0 Panics über FFI (`CTX_ERR_PANIC`), `ctx_emergency_wipe` vernichtet alle Slots, ROS-2-Replay grün | `D-190`, `D-204` / `B-48` |
| B-6 | Kalibrierung, DE-Retrieval, Weltmodell, Kognition & Checkpoints | Rohfeature-Kalibrierung (`ECE ≤ 0,05`, Abstention `AUROC ≥ 0,80`, Falschablehnung `≤ 5 %`), DE-Hybrid-Gate (`Δ nDCG@10 ≥ +0,03` auf GermanQuAD/MIRACL-de/GerDaLIR), Graph-Gate (`Δ nDCG@10 ≥ +0,02`), Konsolidierung Stufe 1 (`≥ 5×` Verdichtung, `≤ 3 %` Rekonstruktionsfehler, Lösch-Default-Kaskade), `RelationIndex` + `GraphErasure` `c1`–`c7` grün, Checkpoints mit `E-9`-Sperre | `D-200`, `D-202`, `D-203`, `D-208` / `B-715`, `B-1069` |
| B-7 | Feldvalidierung (`A-11b`, G4) | ≥ 14–30 Tage Replay realer Pilotpartner-Logs ohne Regression | `D-195` |

#### Gate C — Release 1.2 (Schatten-Adaptivität & Großskalierung)

- Jedes Modul in `contextra-adapt` (Velocity-PI: Überschwingen ≤ 20 %, Einschwingzeit ≤ 10 Samples; JSD+Catoni-CUSUM: ≤ 1 Fehlalarm / 7 Tage; Cholesky-LinUCB/FC-TS: ≥ 20 % Ersparnis bei ≤ 1 Pp Qualitätsverlust über ≥ 1.000 Entscheidungen mit 95-%-Bootstrap-CI > 0 via IPS; ≤ 2 % CPU) besteht G3 + G4 (≥ 14 Tage Schattenbetrieb) gegen die feste Baseline (`Cascade`).
- DiskANN (`RAM ≤ max_ram_mb`), RaBitQ (Recall-Verlust ≤ 0,01 bei ≥ 4× kleinerem RAM als SQ8), Stufe-2-Konsolidierung + GASP (-50 % unbelegte Aussagen) bestehen je ihr eigenes G3-/G4-Gate.

---

## Anhang A: Verbindliche Kernkonstanten (einzige Quelle: `contextra-types`, `R-14`)

| Name | Typ | Wert | Status | Begründung |
| --- | --- | --- | --- | --- |
| `STORE_FORMAT` | `u32` | `8` (Ist), Zielformat 9 nur bei Neubau (`D-207` §1.5 / `D-208` §2.2) | `[F]` | Formatbruch vor 1.0 zulässig, danach Migrationspflicht (`D-207`). |
| `MAX_SEARCH_K` | `usize` | `1_000` | `[F]` | Öffentliche API-Suchgrenze (`LOCAL_MAX_SEARCH_K = 10_000` intern). |
| `MAX_INGEST_DOC_BYTES` | `usize` | `10 MiB` | `[F]` | Harte Rohdokument-Grenze vor dem Chunker (`contextra-ingest`). |
| `MAX_RECORD_BYTES_MICRO / EDGE / BASE` | `usize` | `256 KiB / 1 MiB / 4 MiB` | `[F]` | Profilabhängige Record-Grenze (`<= 0,25 · LOG_SEGMENT_BYTES`, `D-201`). |
| `MAX_VISITED_NODES` | `usize` | `10_000` | `[F]` | BFS-/Graph-Obergrenze. |
| `MAX_HYPEREDGE_PARTICIPANTS` | `usize` | `64` | `[F]` | Obergrenze je Hyperkante. |
| `MAX_FILE_BYTES_MICRO / EDGE / BASE` | `u64` | `4 / 16 / 64 MiB` | `[F]` | Harte Dateigrößen-Kappe für `INV-ENOSPC-1` (`D-201`). |
| `LOG_SEGMENT_BYTES_MICRO / EDGE / BASE` | `u64` | `2 / 8 / 32 MiB` | `[F]` | Log-Segmentgrößen, vorab genullt, nie wiederverwendet (`D-207`). |
| `ERASE_RESERVE_MIN_MICRO / EDGE / BASE` | `u64` | `16 / 64 / 192 MiB` | `[F]` | `≥ ceil(1,33 · B_min)` für garantiertes Umlagern bei vollem Datenträger (`D-201`). |
| `IO_ALIGN` | `usize` | `4_096` | `[F]` | Ausrichtung aller versiegelten Dateien, Blöcke, Superblock-Plätze und Format-9-Log-Gruppen (`INV-LOG-1`, `D-207`, `D-208`). |
| `INLINE_VALUE_MAX` | `usize` | `128` | `[P]` | Größter direkt im Schlüsselindex gespeicherter Wert ohne Personenbezug (`D-207`). |
| `IDEMPOTENCY_WINDOW` / `_MICRO` | `usize` | `65_536` / `16_384` | `[F]` / `[P]` | Gemerkte Idempotenzschlüssel (`D-207`). |
| `GROUP_WINDOW_US_MAX` / `GROUP_MAX_ITEMS` | `u64` / `usize` | `250` / `16` | `[P]` | Sammeln der Spuren P1 bis P3 (`D-187`, `D-207`, `D-209`). Einheit ist **Mikrosekunden**: Ein Solo-Schreiber wartet `0 µs`, ab `≥ 2` parallelen Schreibern höchstens `250 µs`. Der frühere Wert `GROUP_WINDOW_MS = 500` war mit dem Latenzziel „Einzel-Commit `≤ 1,2×` Roh-`fdatasync`“ (gemessen 2,21 ms, `EXP-2`) um Faktor 2000 unvereinbar. |
| `SNAPSHOT_LEASE_SECS` | `u64` | `30` | `[P]` | Höchstlebensdauer eines Lese-Snapshots (`D-207`). |
| `PT_FANOUT` / `PT_ENTRY_BYTES` | `usize` | `32` / `48` | `[P]` / `[F]` | Verzweigungsgrad und Eintragsgröße der strukturteilenden Zeigertabelle; `32` hält eine Pfadkopie bei 1 Mio. Schlüsseln bei vier Ebenen (`INV-VIEW-2`, `D-209`). |
| `KEYRUN_MAX_DELTAS` / `KEYRUN_RESTART_INTERVAL` | `usize` | `4` / `16` | `[F]` / `[P]` | Höchstzahl der Delta-Läufe neben der Basis und Restart-Abstand im Schlüssellauf; begrenzt die Sondierungen je Punktlesen (`D-207`). |
| `MAX_LOCKED_VAULT_BYTES` | `usize` | `524_288` | `[F]` | Obergrenze des `mlock`-Vaults für Schlüsselmaterial (512 KiB, `contextra-sys`, `B-202`). |
| `RELOCATE_DEAD_RATIO_BPS` | `u16` | `5_000` | `[P]` | Anteil toter Bytes in Basispunkten (50,00 %), ab dem ein Segment umgelagert wird (`D-207`, `D-209`). Ganzzahlig statt `f64`, weil die Schwelle Entscheidungslogik ist und bitgleiche Ergebnisse zugesichert sind (`D-185`, `R-8`). |
| `PURGE_DEADLINE_HOURS_REGULATED / BASE` | `u32` | `24 / 168` | `[P]` | Frist bis zur physischen Entfernung (`D-207`). |
| `OFFLINE_PII_GRACE_DAYS_REGULATED / BASE` | `u8` | `0 / 7` | `[F]` | Offline-Frist für Höchstfristen (`D-203`, `D-207`). |
| `EXACT_SQ8_SCAN_THRESHOLD` | `usize` | `5_000` | `[P]` | Kostenbasierter Crossover auf exakten SQ8-Bitmap-Scan (`D-202`). |
| `DEADLINE_CHECK_STRIDE` | `usize` | `64` | `[P]` | Kooperative Abbruchprüfung in allen CPU-Suchschleifen (`D-204`). |
| `P0_QUEUE_RATIO` | `f64` | `0.5` | `[F]` | Reservierte P0-Hälfte mit Coalescing + `CTX_ERR_P0_OVERFLOW` (`D-204`). |
| `AEAD_MAX_MESSAGES_PER_SUBKEY` | `u64` | `1 << 30` | `[F]` | Konservative Key-Rotation-Schwelle für AES-256-GCM-SIV (`D-203`). |
| `MAX_BATCH_DOCS` | `usize` | `64` | `[P]` | Obergrenze je `upsert_batch`-Aufruf (`B-751`, `D-208`). |
| `MAX_CUTOVER_RETRIES` | `usize` | `64` | `[F]` | Harte Retry-Grenze bei ≥ 2 überlappenden Cutovern (`INV-CUTOVER-1`, `D-208`). |
| `HNSW_MIN_VECTORS` | `usize` | `5_000` | `[P]` | Schwelle ab der `Edge`/`Standard` segmentiertes HNSW statt Flat-SQ8 nutzt (`D-208`). |
| `FLAT_TAIL_FLUSH_THRESHOLD` / `MAX_HNSW_SEGMENT_VECTORS` | `usize` | `4_096` / `32_768` | `[P]` | Flat-Tail-Kappe und maximale Segmentgröße im segmentierten HNSW (`D-208`). |
| `WAL_CHECKPOINT_MAX_FRAMES_MICRO / EDGE / BASE` | `u64` | `1_000 / 2_000 / 4_000` | `[P]` | Auto-Checkpoint-Cap zur Begrenzung der Crash-Open-Zeit (`D-208`). |
| `INSTANT_REPLAY_FRAME_LIMIT` / `REPLAY_BATCH_FRAMES` | `usize` | `2_000` / `256` | `[P]` | Sofort-Replay-Grenze (+ `IndexCatchingUp`) und Batchgröße der Replay-Pipeline (`D-208`). |
| `ARGON2_MEM_KIB_MICRO / EDGE` | `u32` | `19_456 / 65_536` | `[F]` | RFC-9106-/OWASP-Speicherhärte ohne Micro-OOM (`D-203`). |
| `RRF_K` | `f64` | `60.0` | `[F]` | Reciprocal Rank Fusion Konstante. |
| `BM25_K1` / `BM25_B` | `f64` | `1.5` / `0.75` | `[F]` | Standard-BM25-Parameter. |
| `HNSW_M` / `EF_CONSTRUCTION` / `EF_SEARCH` / `RECALL_EF_FLOOR` | `usize` | `16` `[F]` / `200` `[P]` / `64` `[P]` / `128` `[P]` | `[F]/[P]` | HNSW-/ACORN-Basisparameter; `RECALL_EF_FLOOR = 128` ersetzt Notwert 800 (`D-208`). |
| `DECAY_DELETE_THRESHOLD` | `f64` | `0.05` | `[F]` | Zerfallsschwelle für Retire-/Verdichtungskandidaten. |
| `CHARS_PER_TOKEN` | `f64` | `2.5` | `[F]` | Konservative Tokenschätzung (Deutsch + Kennungen). |
| `DEFAULT_TEXT_WEIGHT` / `DEFAULT_VECTOR_WEIGHT` | `f64` | `0.65` / `0.35` | `[P]` | Zielkandidat; Code derzeit `0.65` / `1.0`, Umstellung nach Messung (`D-206`). |
| `PRESSURE_WAL_ELEVATED` / `CRITICAL` | `usize` | `100` / `500` | `[P]` | Rückstau-Schwellen wartender Commits. |
