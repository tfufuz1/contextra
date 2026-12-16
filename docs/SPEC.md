# Contextra – Master-Spezifikation (v8.1 — Unified Dual-Purpose Core)

*Stand: 2026-12-16 · Code-Basis: `HEAD 4be04da695` · Entscheidungsregister: [`docs/ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) (Rev. 19, aktiv `D-180` bis `D-204`)*

*Neu in v8.1 (Audit- & Konsistenzschluss zu v8.0): Behebung aller 8 Widersprüche (W1–W8) und 9 blinden Flecken (BF1–BF9): getrenntes Schlüsselmedium `keys/subjects.kdb` gegen zirkuläres CryptoShred, vollständiger `ctx_emergency_wipe` inkl. Offline-Recovery-Slot, asymmetrischer Offline-Konservatismus für Höchst- vs. Mindestfristen, `Hold-DEK`-Re-Keying für kollisionsfreies `LegalHold` + `Subject-DEK`-Shredding, Schlüsselmodell für Indizes & Mehr-Subjekt-Dokumente, `compat_flags`/`incompat_flags` gegen Format-8-Downgrades, `ErasureLayer`/`LayerScanner` (`c1`–`c7`) für `RelationIndex`, eindeutige Trennung `delete` (Retire) vs. `erase` (Purged) samt CLI-Exit-Codes `9`/`10`, Micro-Vektor-Ziel (`≤ 50k×384d`), zweiphasiges Argon2id-Boot-Budget, profilskaliertes `MAX_RECORD_BYTES`, konsistentes `P0_QUEUE_RATIO = 0.5` + `ObserveRejectReason::P0Overflow` (`D-187`), Kalibrierung/Abstention einheitlich in Release 1.1 (Gate B), Löschen als sicherer Default für transitive Ableitungen, leere Graph-Queue als Vorbedingung von `DeletionProof`, verbindliches `[profile.release-ffi]` (`panic = "unwind"` + Compile-Time-Gate) sowie präzisierte Ist/Soll-Trennung in `R-1`/`R-5`.*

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

1. **`docs/SPEC.md`** (diese Datei, v8.0) — einziger stabiler Architektur-, Produkt- und Engineering-Vertrag für B2B-DSGVO-RAG und Physical AI.
2. **`docs/ENTSCHEIDUNGEN.md`** — Index der Einzelentscheidungen unter `docs/entscheidungen/` (`D-180` bis `D-204`). Ältere Kennungen sind vergeben, ihr Herleitungstext ist entfernt; Nachweis in [`docs/entscheidungen/00-historische-kennungen.md`](entscheidungen/00-historische-kennungen.md).
3. **`capabilities.toml`** — Ringe, Reifegrade, Unsafe-Inseln und erlaubte Kanten (`may_depend_on`), erzwungen durch `tests/arch`.
4. **`BACKLOG.md`** in der Wurzel (Regeln, crate-übergreifende Verträge) und je Crate (`D-194`). Keine `PLAN.md`-, `HANDOFF.md`- oder Schatten-Auditdateien.
5. **Code am HEAD mit grünen Tests** sowie die automatisch generierte **`docs/WORKSPACE_MAP.md`**.
6. **Beschreibend:** `README.md` (Wurzel und je Crate), `CLAUDE.md`, `tools/README.md`.
7. **Informativ (nicht normativ):** `docs/physical-ai/` (historische Recherchen, Audit-Grundlage und Entwürfe, vollständig in diese SPEC v8.0 überführt), `docs/research/` (Index [`docs/research/INDEX.md`](research/INDEX.md)), `evidence/`.

Generierte Detailberichte (Interface-Spezifikation, Coupling-Report) werden **nicht** eingecheckt, sondern nach `target/reports/` oder in das git-ignorierte `docs/kontext/` geschrieben (`D-119`; `python3 tools/ctx.py doku`).

---

## 2. Produktauftrag, Dual-Purpose-Architektur und Profile (`D-171`, `D-180`, `D-192`, `D-195`, `D-200`)

### 2.1 Mission und Produktversprechen

Contextra ist eine **eingebettete, crash-sichere, budgetgebundene Wissens-, Retrieval- und Langzeitgedächtnis-Engine in Rust** für zwei gleichrangige Einsatzwelten auf genau einem gehärteten Speicherkern:
1. **Lokales DSGVO-RAG (B2B-OEM, Kanzleien, Kliniken, Mittelstand):** Deutsche und mehrsprachige Volltextsuche (BM25/WAND), optionale Vektorsuche, verifizierbare physische Löschung (`Purged`), Subject-DEK-`CryptoShred` und extern prüfbare Ed25519-Löschnachweise — vollständig offline.
2. **Autarkes Physical-AI-Langzeitgedächtnis (Robotik, Embedded-KI auf ARM64/x86_64):** Deadline-gebundener Anytime-Abruf, lock-freier Beobachtungs-Ingest, monotones Zeitmodell ohne Wanduhr-Abhängigkeit, bitemporale Relationen/Wissensgraph und deterministische Kognition — unter strikten RAM-, Flash- und Energiebudgets.

**Sechs verbindliche Produktversprechen:**
1. **Crash-sicher:** Jeder Commit ist genau ein atomarer `MFW5`-WAL-Frame mit monotoner `CommitSeq` (`INV-COMMIT-1`). Nach Stromausfall startet der Store konsistent (`INV-RECOVER-1`).
2. **Budgetgebunden:** RAM (`max_ram_mb`), CPU-Fristen, Flash-Schreibvolumen (`WA`, TBW) und I/O-Bandbreite sind hart begrenzt.
3. **Nie im Regelkreis (`INV-ROB-1`):** Contextra steuert keine Aktoren und liegt niemals im Pfad einer Sicherheitsfunktion.
4. **Erklärbar & deterministisch:** Jedes Ergebnis trägt Herkunft, Zeit, Vertrauensstufe und Signal-Provenienz; gleiche Eingabe + Zustand + Seed liefern bytegleiche Ergebnisse.
5. **Nachweisbar löschbar:** Physische Entfernung aus aktiven Dateien in `data_dir` plus Subject-DEK-`CryptoShred` und extern prüfbarer Ed25519-`DeletionProof` innerhalb der klar dokumentierten Garantiegrenze (§9.2).
6. **Offline (`INV-EGRESS-1`):** Kein Netzwerkport im Kern, keine Cloud-Pflicht, kein Cloud-Egress-Pfad im gesamten Kern und Robotikprofil.

### 2.2 Vier kanonische Erweiterungsnähte (`D-200`)

Alle B2B-, Robotik- und wiederhergestellten historischen Funktionen binden ausschließlich an diese vier Schnittstellen an (erzwungen durch `tests/arch`):

1. **Persistenz-Naht (`CommitApplier` + `_ctx.`-Präfix, `STORE_FORMAT = 8` eingefroren):** Alle Zustände (Dokumente, `_ctx.*`-Beobachtungen, `_ctx.relations`, Graph-Batches, Konsolidierungs-Provenienz, `RetentionPin`, `SubjectKeyRegistry`, versionierte Adaptivitätszustände) laufen ausschließlich als `CommitRequest` durch `LsmStorage::submit_commit`. `EngineApplier` synchronisiert bestätigte Batches atomar in RAM-Sichten. Kein 2PC, kein Seitenpfad.
2. **Lese- und Frist-Naht (`QueryScope` + `SearchBudget` + `SearchLimiter`):** Kein Modul greift direkt auf den Store zu. Jeder Lesezugriff pinnt genau einen `CommitSeq` (`INV-SEARCH-1`), erhält die vorab berechnete `allowed: RoaringBitmap` (`D-202`) und prüft kooperativ `DeadlineGuard` alle `DEADLINE_CHECK_STRIDE = 64` [P] Schritte.
3. **Lösch- und Nachweis-Naht (`ErasureLayer` + `LayerScanner` + Provenienz-Kaskade):** Jedes zustandsbehaftete Modul implementiert `ErasureLayer` + `LayerScanner` und besteht `c1_idempotence` bis `c7_gate_respect` in `contextra-testkit`. Abgeleitete Artefakte (Relationen, Entitäten, Konsolidierungs-Zusammenfassungen) tragen zwingend Quellen-Provenienz (`derived_from` / `provenance_docs`).
4. **Fassaden- und Profil-Naht (`I-FAS-2`-Sub-Handles + `DeploymentProfile`):** `Contextra` bleibt auf ≤ 20 Methoden begrenzt (`crates/contextra/tests/api_surface.rs`). Domänen-APIs werden über geborgte Sub-Handles exponiert: `observations()`, `relations()`/`graph()`, `maintenance()`, `compliance()`.

### 2.3 Auflösung der sechs Dual-Purpose-Zielkonflikte

| Zielkonflikt | Verbindliche Lösung in Contextra v8.0 |
| --- | --- |
| **1. Checkpoints vs. Art. 17 DSGVO** | `contextra-checkpoint` bleibt hinter Feature `checkpoint` (Default aus) bis zur Implementierung der Tombstone-Restore-Sperre (`E-9`) und eines `WitnessLayer::Checkpoints`-Scanners. In `Regulated` sind unbereinigte Hardlinks im `data_dir` verboten. |
| **2. Konsolidierung & Graph vs. Art. 17 DSGVO** | Harte Provenienzpflicht (`derived_from` / `provenance_docs`). `erase` sperrt betroffene Ableitungen in `Gated` sofort und **löscht alle transitiven Ableitungen** als sicheren Default (`D-203`); deterministische Neuberechnung von Stufe-1-Zentroiden läuft ausschließlich nachgelagert im Hintergrund. Auto-Extraktion ist in `Regulated` aus. |
| **3. Wanduhr (Audit/TTL) vs. Offline-BootClock** | Ordnung, `TimeIndex` und kognitiver Decay nutzen ausschließlich `CommitSeq` bzw. `(boot_epoch, CLOCK_BOOTTIME)` (`INV-ROB-5`, `D-202`). Kalendarische Rechtsfristen nutzen `RetentionClass` mit **asymmetrischem Offline-Konservatismus** (§9.2): Mindestfristen zählen offline nur akkumulierte `CLOCK_BOOTTIME` (nie zu früh löschen), Höchstfristen erfordern in `Regulated` eine batteriegepufferte RTC oder NTS-Sync (`contextra doctor`-Gate) plus rückwirkenden Abbau nach Zeitsync. |
| **4. Office-Ingest & Wortschätze vs. Edge-Footprint** | Optionale Cargo-Features `ingest-office` (`contextra-ingest`) und `domain-vocabs` (`contextra-text`): im B2B-CLI/MCP standardmäßig an, im Robotik-Edge-Build per `--no-default-features` abwählbar (`D-195`). |
| **5. Cloud-Egress-DLP vs. Offline-Garantie** | Striktes Egress-Verbot (`INV-EGRESS-1`) im Kern und Robotikprofil. Optionales B2B-Cloud-Sanitisierungs-Gateway nur als separates Ring-4-Crate (`contextra-egress-guard`, Release 1.2+), nie im Robotik-Dependency-Graphen. |
| **6. Adaptivität vs. Determinismus & Sicherheit** | Vollständige Isolation in Ring-3-Crate `contextra-adapt` (Release 1.2, Feature aus, ≤ 2 % CPU), verpflichtender Schattenmodus (`INV-ROB-8`), harte Klemmen, korrigierte Mathematik (`D-204`) und automatischer Rückfall auf feste Baselines. |

### 2.4 Release-Stufen, Lieferform und Lizenz (`D-171`, `D-172`, `D-195`)

- **Release 1.0 („Verified Core & Compliance Bridge“ — Gate A):** Messbar gehärteter Speicherkern auf Linux (`x86_64`, `aarch64`), Schließung aller Kern-Blocker (`B-706`, `B-501`, `B-704`, `B-44`, `B-42`, `B-43`), `O_DIRECT` + S3-FIFO, `INV-ENOSPC-1` + CoW-FS-Sperre, Cold-Poison-Recovery, korrigierte Notabschaltung, SQ8-in-RAM + Disk-`f32`-Rescoring + ARM64-NEON-`u8`, Streichung von `TxBuffer`/SSI, Pre-Scope-Retrieval + SQ8-Crossover + ACORN-1 + RRF, getrenntes Schlüsselmedium `keys/subjects.kdb` + Subject-DEK-`CryptoShred` + zweistufiges `verify-erased` + Ed25519-`DeletionProof` v3/v4 + WAL-`prev_tag`-Chaining + PII-freies Audit-Log + `RetentionClass`/`LegalHold` (`Hold-DEK`) + HPKE-Export + `mlock` + CRA-SBOM.
- **Release 1.1 („Physical-AI-Profil, C-ABI, Weltmodell, Kalibrierung & Kognition“ — Gate B):** `search_within`/`recall_within` (L1-/L2-Permits), `try_observe` (P0–P3 mit P0-Coalescing), `(boot_epoch, CLOCK_BOOTTIME)` + `TimeIndex`, `erase_source`, `RetentionPin`, Profil `Micro`, gehärtete C-ABI `contextra-ffi` + externe ROS-2-Brücke (Actions), Rohfeature-Kalibrierung & statische Split-Conformal-Abstention (`ECE ≤ 0,05`, `AUROC ≥ 0,80`), vertikale `_ctx.relations`-/`contextra-graph`-Verschmelzung (Hyperkanten, gewichtetes Forward-Push-PPR, PathRAG, Leiden, `CONTRADICTS`, Edge-Reinforcement, `RelationIndex` mit `ErasureLayer`/`c1`–`c7`), Clean-Room-Habituation, korrigierter `StepFloor`/adaptiver Decay, Konsolidierung Stufe 1 + Transitivity Veto + Grounding, `ClmScratchpad` + Missionsschleife/DLQ, optionaler Reranker, `DiBuD`, `AdaptiveEf`, Checkpoints mit Tombstone-Restore-Sperre (`E-9`).
- **Release 1.2 („Schatten-Adaptivität & Großskalierung“ — Gate C):** `contextra-adapt` (Velocity-PI, Homöostat, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, Online-ACI, IPS, Replicator), DiskANN (Vamana), RaBitQ, Konsolidierung Stufe 2 + GASP-Grounding, KV-Cache/KIVI (neuer Port in `contextra-ports`), `contextra-py`, optionales Ring-4-`contextra-egress-guard`.
- **Lizenzmodell (`D-172`, `D-195`):** **Ist (Statisch geprüft):** `Cargo.toml` deklariert `MIT OR Apache-2.0`. **Soll / Ziel vor 1.0 (`B-30`, nur auf Anweisung des Besitzers):** Dual-Licensing (**AGPLv3 + kommerzielle OEM-Lizenz**) plus gebührenfreie Startup-/Pilot-Evaluierungslizenz.
- **Dauerhafte Nicht-Ziele:** Echtzeitsteuerung/Aktorik (`INV-ROB-1`), Rohsensor-/Audio-/Video-Verarbeitung, In-Process-LLM-Inferenz im Kern, WASM-Merge-Operator, Legacy-2PC, alternative Storage-Backends (`redb`/`sled`), GUI, eigene Benutzerverwaltung, Cloud-Egress im Kern, Rechtsberatung.

### 2.5 Einsatzprofile (`DeploymentProfile`, `D-192`, `D-201`)

Jedes Profil erfüllt streng $\sum \text{Teilbudgets} \le 0{,}88 \cdot \text{max\_ram\_mb}$ (≥ 12 % Sicherheitsmarge) sowie `INV-ENOSPC-1`: $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min} \rceil$ mit $B_{\min} = \lceil 1{,}15 \cdot (\text{MAX\_FILE\_BYTES} + \text{WAL\_SEGMENT\_BYTES} + 4\text{ MiB}) \rceil$. Ungültige Kombinationen werden in `ContextraBuilder::build()` fail-closed abgelehnt (`INV-CFG-1`).

| Eigenschaft | `Micro` (1.1+) | `Edge` | `Standard` / `Base` | `Regulated` |
| --- | --- | --- | --- | --- |
| Referenzhardware | R0 (Cortex-A, 1 GB, eMMC) | R2 (Jetson Orin NX 16 GB, NVMe) | R1 (x86_64 IPC, ≥ 16 GB, NVMe) | R1 / R2 (Pflege, Klinik, öffentl. Raum) |
| Hartes `max_ram_mb` | `128 MiB` (`112` Summe) | `512 MiB` (`400` Summe) | `4.096 MiB` (`2.304` Summe) | `4.096 MiB` (`2.304` Summe) |
| MemTable (Active + Imm) | `4 + 4 = 8 MiB` | `32 + 32 = 64 MiB` | `128 + 128 = 256 MiB` | `128 + 128 = 256 MiB` |
| Compaction-Streaming-Peak | `16 MiB` | `48 MiB` | `256 MiB` | `256 MiB` |
| S3-FIFO Cache (`O_DIRECT`) | `16 MiB` (`2` Shards) | `64 MiB` (`8` Shards) | `512 MiB` (`32` Shards) | `512 MiB` (`32` Shards) |
| Vektor-RAM-Kappe | Flat SQ8 (`≤ 28 MiB`, Ziel `≤ 50k×384d ≈ 19,1 MiB`) | SQ8-in-RAM + ACORN-1 + Disk-`f32` (`≤ 72 MiB`, `100k×384d`) | SQ8/`f32` + ACORN-γ (`≤ 512 MiB`) | wie `Standard` |
| `MAX_FILE_BYTES` `[F]` | `4 MiB` | `16 MiB` | `64 MiB` | `64 MiB` |
| `WAL_SEGMENT_BYTES` `[F]` | `2 MiB` | `8 MiB` | `32 MiB` | `32 MiB` |
| `MAX_RECORD_BYTES` `[F]` | `256 KiB` | `1 MiB` | `4 MiB` | `4 MiB` |
| `erase_reserve_bytes` `[F]` | `≥ 16 MiB` | `≥ 64 MiB` (Vorgabe `128 MiB`) | optional (`≥ 192 MiB` wenn an) | **`≥ 192 MiB` (Pflicht)** |
| Durability & WAL | `Synced` | `Synced` (opt. AEAD) | `Synced` (AEAD) | **`Synced` + AEAD + `prev_tag`-Kette** |
| Verschlüsselung & Argon2id | Opt. (`19 MiB, t=3, p=1`) | Empf. (`64 MiB, t=3, p=4`/TPM2) | Standard (`64 MiB, t=3, p=4`) | **Pflicht** (TPM2 Signed PCR + Recovery) |
| `SameDevicePolicy` (`D-191`) | `Warn` | `Warn` | `Allow` | **`Reject`** |
| `use_mmap` (`D-196`) | verboten | aus (schaltbar) | aus (schaltbar) | **verboten** |
| CoW-FS (`btrfs`/`ZFS`) | fail-closed abgelehnt | fail-closed abgelehnt | Warnung | **fail-closed abgelehnt** |
| `ComputePool`-Threads | `1` | `≤ 2` | automatisch | `≤ 2` |
| Compaction-I/O-Limit `[P]` | `8 MiB/s` | `32 MiB/s` | `None` | `32 MiB/s` |
| WA-Alarm / TBW-Schutz | `WA > 4` + Tages-TBW | `WA > 6` + Tages-TBW | `WA > 8` | `WA > 8` |
| Löschmodus & Nachweis | Physisch (`Purged`) | Physisch + opt. Subject-DEK | Subject-DEK + Physisch | **Subject-DEK + Ed25519-Proof + Audit** |

**Zweiphasiges Boot-Budget (`Micro`):** Argon2id (`19 MiB`) läuft zwingend in Phase 1 (*vor* Allokation von Block-Cache, MemTable, Vektor-Index und Compaction-Puffer) und gibt seinen zeroizten Arbeitsbereich frei, bevor die Steady-State-Strukturen (`≤ 112 MiB`, `16 MiB` Reserve) allokiert werden. Größere Rohdokumente (`MAX_INGEST_DOC_BYTES = 10 MiB`) werden vor `submit_commit` zwingend im Chunker in Records `≤ MAX_RECORD_BYTES` zerlegt.

---

## 3. Architektur, Ringe, Workspace-Topologie und EPAG (`D-200`)

Die verbindliche, automatisch aus `cargo metadata` erzeugte Übersicht aller Workspace-Mitglieder, Abhängigkeiten und Cargo-Features steht in **[`docs/WORKSPACE_MAP.md`](WORKSPACE_MAP.md)** (**Verifiziert**).

### 3.1 Ring-Modell (`capabilities.toml`, geprüft durch `tests/arch`)

Abhängigkeiten zeigen ausschließlich in denselben oder einen niedrigeren Ring (`INV-LAYER-1`). Ring 0 ist frei von `tokio` in normalen `[dependencies]` (`INV-LAYER-2`). `unsafe` ist ausschließlich in den Unsafe-Inseln erlaubt (`INV-UNSAFE-1`: `contextra-sys`, `contextra-simd`, ab 1.1 `contextra-ffi`); alle anderen Crates tragen `#![forbid(unsafe_code)]`.

| Ring | Crates (Ist-Stand & Ziel) | Rolle | Release |
| --- | --- | --- | --- |
| **Ring 0** | `contextra-types` | Domänentypen, IDs (`DocId` 128-Bit, `TenantId` ohne `Default`), `ContextraError`, `DeploymentProfile`, `SearchBudget`, `DetMap`, `DecayFunction`, alle Kernkonstanten (einzige Quelle) | 1.0 |
| **Ring 0** | `contextra-ports` | Traits: `Clock`, `BootClock`, `DeadlineTimer`, `Rng`, `Vfs`, `Embedder`, `CommitApplier`, `ErasureKernel`, `ErasureLayer`, `LayerScanner`, `LayerWitness`, `GroundingValidator`, `MetricsSink` | 1.0 |
| **Ring 0** | `contextra-sys` | **Unsafe-Insel 1:** `fsync`, `fdatasync`, `sync_dir`, `write_atomic`, `DirLock`, `O_DIRECT`/`pread`, `POSIX_FADV_DONTNEED`, `statfs` (CoW-Prüfung), `CLOCK_BOOTTIME`/`boot_id`, `mlock` | 1.0 |
| **Ring 0** | `contextra-simd` | **Unsafe-Insel 2:** Distanzkerne (`f32`, `f32_bytes`, `u8`/SQ8) für AVX2, AVX-512, ARM64-NEON, Scalar mit Laufzeit-Dispatch | 1.0 |
| **Ring 0** | `contextra-crypto` | AES-256-GCM-SIV, HKDF, Argon2id, `KeyProvider`, `SubjectKeyRegistry`, Ed25519-`DeletionProof`, WAL-`prev_tag`/Audit-HMAC, HPKE (RFC 9180), Zeroize | 1.0 |
| **Ring 0** | `contextra-vector` | Flat-SQ8 (+ Disk-`f32`-Rescoring), SQ8-Quantisierer, HNSW, ACORN-1/ACORN-γ, `AdaptiveEf` (1.1), DiskANN & RaBitQ (1.2) | 1.0 |
| **Ring 0** | `contextra-text` | BM25, BM25F, Block-Max-WAND, `search_stoppable`, deutscher/englischer Analyzer + Kennungs-Tokenizer, Feature `domain-vocabs` | 1.0 |
| **Ring 0** | `contextra-graph` | CSR-Graph, gewichtetes Forward-Push-PPR, Hyperkanten, Leiden, Konnektivität, Edge-Reinforcement, `GraphErasure` (Feature `graph`, 1.1) | 1.1 |
| **Ring 1** | `contextra-store` | LSM, WAL `MFW5`, Segmente `CSG2`, `ACT7`, `CSB1`, SSTable V5, Manifest, MVCC, S3-FIFO-Cache, `BudgetLedger`/`MemoryGovernor`, Streaming-Compaction, `StoreErasureKernel` | 1.0 |
| **Ring 1** | `contextra-checkpoint` | Hardlink-Klone + BLAKE3-Manifest + Tombstone-Restore-Sperre (`E-9`, Feature `checkpoint`, 1.1) | 1.1 |
| **Ring 2** | `contextra-ingest` | Einziger Chunker, Beobachtungsvalidierung, Feature `ingest-office` (PDF/DOCX/RTF/LaTeX/E-Mail) | 1.0 |
| **Ring 2** | `contextra-infer-http` | Lokale HTTP-/Unix-Socket-Embeddings (`localhost`-only, `INV-EGRESS-1`) | 1.0 |
| **Ring 3** | `contextra-engine` | Collections, `submit_commit`, `EngineApplier`, Pre-Scope-Hybridsuche, Fusion (RRF/`DiBuD`), Rohfeature-Kalibrierung/Abstention, Packer, Löschkette, `_ctx.relations` + PathRAG, Habituation, Decay, Konsolidierung, `ClmScratchpad` | 1.0 / 1.1 |
| **Ring 3** | `contextra-adapt` | Velocity-PI, Homöostat, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, Online-ACI, IPS, Replicator (Feature-gegatet, Schattenmodus) | 1.2 |
| **Ring 4** | `contextra`, `contextra-cli`, `contextra-mcp`, `contextra-ffi` (1.1) | Öffentliche Fassade (`I-FAS-2` ≤ 20 Methoden + Sub-Handles), CLI, Stdio-MCP-Server, **Unsafe-Insel 3** C-ABI (`contextra-ffi`, 1.1) | 1.0 / 1.1 |
| **Tooling** | `contextra-testkit`, `tests/arch`, `tests/e2e`, `contextra-bench`, `storebench` | Fehlerinjektion, Crash-Enumeration, Architektur-Gates, E2E-Abnahme, Benchmarks/Replay | 1.0 |

### 3.2 Verifizierte Ist-Bestandsaufnahme & EPAG-Wiederherstellung (`D-200`)

Alle 23 historischen Referenz-Commits (Kategorie B) sowie 16 von 17 Kategorie-C-Algorithmen wurden am 2026-12-16 im lokalen Git-Repository **statisch geprüft**; einzig **Habituation** existiert nicht in der Git-Historie und wird im Clean-Room neu implementiert.

- **Kategorie A (im `HEAD`, verdrahten/optimieren):** `ACORN` (`contextra-vector`), `SQ8` (Dual-RAM auf SQ8-resident + Disk-`f32`-Rescoring umstellen), `AdaptiveEfStateMachine` (derzeit `#[cfg(test)]`), `BM25`/`Block-Max-WAND`/`search_stoppable` (`contextra-text`), `BootClock`/`DeadlineTimer`/`DecayFunction`, laufender `_ctx.relations`-Pfad (`contextra-engine`), `contextra-graph` (10.545 LOC, `ahash` → `DetMap`), `contextra-checkpoint` (erst nach `E-9`).
- **Kategorie B (verifizierte Git-Anker, EPAG-Portierung):** Ed25519 `DeletionProof` v3/v4 (`ea157f1cb`, `a11f9e579`, `5b213a3b8`), WAL-Verkettung (`b44620591`, `be04a41a5`, `e86159566`), `ScopeKeyring` (`5eb77c97d`), `mlock`-Vault (`4e4d6e915`), Hyperkanten (`ba8a1832b:archiv/v0/crates/contextra-graph/src/hyperedge.rs`), Maintenance/Konsolidierung (`ce6505785`, `fed037d62`, `6d35858ff`, `30eec4fb5`), Kantenverstärkung/Widerspruch (`278ca40ca`, `a8f95726a`), `ClmScratchpad` & `StateGraph` (`4efb4ced3`, `33c14ae49`), `contextra-adapt` (`ba8a1832b`, `a6021318e`, `6ad439d27` — mathematisch korrigiert nach `D-204`).
- **Kategorie C (verifizierte Git-Anker in `ba8a1832b` / `076a9882e` / `d7d9de6f2`, EPAG):** `platt.rs`, `isotonic.rs`, `conformal.rs`, `dibud/`, `transitivity_veto.rs`, `path_rag/`, `community.rs` (Leiden), `catoni` (`drift.rs`), `replicator.rs` (`d7d9de6f2`), `quantize_rabitq.rs`, `diskann/`. **Clean-Room:** `habituation`.
- **EPAG-Regel:** Isolierte Entnahme (**Extract**, nur bei < 500 LOC isolierbarem mathematischem Kern mit Tests, sonst Clean-Room) → Härtung auf `R-1`/`R-3`/`R-5` (**Purify**) → Anbindung nur über die 4 Nähte (**Adapt**) → Freigabeleiter `G0`–`G5` (**Gate**).

---

## 4. Engineering-Regeln (`R-1`–`R-14`) und Invariantenregister

### 4.1 Engineering-Regeln

- **R-1 Zero-Panic & kein stilles Verwerfen (`D-85`, `D-93`, `D-204`):** **Ist (Verifiziert):** Workspace-Lints und `-F`-CI-Gate verbieten `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`; `await_holding_lock` und `await_holding_refcell_ref` stehen in `Cargo.toml` auf `deny`. **Soll vor 1.0:** Das `-F`-CI-Gate wird workspace-weit um `await_holding_lock`, `await_holding_refcell_ref` und `string_slice` erweitert; Parser, Codecs, Kryptografie und Budget-Accounting nutzen strikt `checked_*`/`saturating_*`-Arithmetik (`clippy::arithmetic_side_effects`). Kein stilles Verwerfen (`Result::ok`, `unwrap_or_default` über `clippy.toml` eingeschränkt).
- **R-2 Unsafe-Inseln & Geheimnisse (`E-57`, `D-190`):** `#![forbid(unsafe_code)]` überall außer `contextra-sys`, `contextra-simd` und `contextra-ffi` (1.1). Jeder `unsafe`-Block trägt `// SAFETY:`. Schlüsseltypen implementieren weder `Clone`, `Default` noch `Serialize`, nur geschwärztes `Debug`, und `ZeroizeOnDrop`.
- **R-3 Determinismus (`D-185`):** Zeit ausschließlich über `Clock`/`BootClock`, Zufall über `Rng` (`OsRng` nur in Allowlist für Krypto/Salts). Keine `std::collections::HashMap`/`HashSet` in Entscheidungslogik; stattdessen `DetMap`/`DetSet` (fester Seed) oder `BTreeMap` (Pflicht bei ausgaberelevanter Iteration und unbegrenzten Fremdschlüsseln). Gilt auch für `contextra-graph` (`B-44`).
- **R-4 Durable Write (`D-84`, `D-109`, `D-182`):** Einziger Durable-Write-Pfad ist `contextra-sys` (`fsync`, `fdatasync`, `sync_dir` → `DirSyncStatus`, `write_atomic`, `DirLock`). Nach echtem `sync_*`-Fehler ist der Handle `Poisoned` — kein zweiter `fsync`-Versuch (`fsyncgate`, `D-201`). Segmentdateien aus Hintergrundläufen werden erst in `staging/` fertig geschrieben und unter `FLUSH_MUTEX` veröffentlicht (`D-182`).
- **R-5 Vollständige Lock-Ordnung (`D-112`, `D-204`):** Kein `.await` unter synchronem Lock. Blockierendes Datei-I/O unter Lock ist ausschließlich für die serielle Publikation unter `FLUSH_MUTEX` zulässig. **Ist (Verifiziert):** `crates/contextra-store/src/lsm/lock_order.rs` erzwingt unter `debug_assertions` 10 Store-Ränge (`100 FLUSH_MUTEX` bis `970 SNAPSHOT_REGISTRY`). **Soll vor 1.0 (`B-518`):** Ausweitung auf ein zentrales `enum LockRank` über alle Workspace-Crates (unregistrierte `Mutex`/`RwLock` per Architektur-Gate verboten):
  `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 200 COMMIT_APPLIER → 250 SUBJECT_KEY_REGISTRY → 300 PENDING_DELETE → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 500 INDEX_VIEWS (VisTable/Text/Vector/Relations) → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`.
- **R-6 Fehlerdesign (`D-110`):** `size_of::<ContextraError>() <= 24` (**Verifiziert**), neue Varianten nur am Ende, vollständiges 1:1-Mapping auf `ErrorClass` (`Input`, `Config`, `Io`, `Corruption`, `Capacity`, `Deadline`, `Policy`, `Internal`).
- **R-7 Lieferkette & CRA-Gate (`D-203`):** Gepinnte Toolchain (`rust-toolchain.toml`, Rust 1.89.0), `--locked` überall, `cargo deny check` + `cargo audit` (0 Advisories, 0 Ban-/Lizenzverstöße) sowie automatische **CycloneDX-1.6-SBOM** (`cargo cyclonedx`) je Release-Artefakt.
- **R-8 Prüfsummen (`D-201`):** CRC-32 IEEE (Bestand) bzw. hardwarebeschleunigtes CRC-32C (SSE4.2 / ARMv8-A CRC via `MFW5`-Header-Flag-Bit für neue/recycelte Segmente + End-Prüfsumme bei Frames > 4 KiB), BLAKE3 für Inhalts-Hashes/Integrität, XXH3 (`Xxh3_128`) für nicht-kryptografische Hot-Path-Hashes.
- **R-9 Build-Profile:** `[profile.release]` und `[profile.bench]` setzen `overflow-checks = true` (**Verifiziert** in `Cargo.toml`). `contextra-ffi` DARF ausschließlich mit `panic = "unwind"` (`[profile.release]` oder dediziertes `[profile.release-ffi]` mit `lto = "fat"`, `panic = "unwind"` — **niemals** `release-dist` oder `release-abort`) gebaut werden; ein `#[cfg(panic = "abort")] compile_error!(...)`-Gate in `contextra-ffi` erzwingt dies fail-closed (`D-204`).
- **R-10 I/O-Fehlerpfade (`D-56`, `D-176`, `D-201`):**
  - `fsync`-EIO im WAL ⇒ Batch `DurabilityOutcomeUnknown`, Store `Poisoned`, kein Retry; Wiederherstellung ausschließlich per Cold-Reload (`recover_from_poison`, §5.2).
  - `ENOSPC` bei Flush/Compaction ⇒ `ReadOnlyDegraded`; Lesen und `erase` bis `Purged` bleiben funktionsfähig.
  - `ENOSPC` beim WAL-Anhang ⇒ Freigabe der vorab allokierten `RESERVE` (`INV-ENOSPC-1`), Ablehnung mit `Rejected(ReadOnlyDegraded)`, `erase` läuft weiter; nach Freiplatz wird `RESERVE` neu angelegt. Ohne Reserve oder auf abgelehntem CoW-FS ⇒ `Poisoned`.
- **R-11 Produkt-Abnahme & Stromausfall-Gate (`D-183`):** E2E-Tests (`tests/e2e --features acceptance`) gegen das Release-Binary ohne Testfeatures. Pflicht-Gate: Crash-Enumeration an jedem beschriebenen Byte-Offset des WAL (`B-42`).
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
| `INV-COMMIT-1` | Ein Commit ist genau ein atomarer `MFW5`-WAL-Frame mit monotoner `CommitSeq`. |
| `INV-COMMIT-2` | Sichtbarkeit ist monoton: Ein Slot ist bei Snapshot `s` sichtbar gdw. `ins_seq <= s < ret_seq`. |
| `INV-RECOVER-1` | Nach jedem Absturz sind alle bestätigten Commits sichtbar, kein unbestätigter halb sichtbar, Indizes konsistent. |
| `INV-RECOVER-2` | Eine entfernte SSTable/`CSG2` taucht nach Absturz nicht wieder auf (Manifest-Eintrag vor Dateilöschung). |
| `INV-WAL-TRUNC-1` | Die High-Water-Mark im Manifest schützt vor unzulässigem Abschneiden des WAL. |
| `INV-COMPACT-1` | Compaction entfernt Tombstones erst, wenn kein aktiver Snapshot sie referenziert. |
| `INV-ENOSPC-1` | `MAX_FILE_BYTES` ist hart an `erase_reserve_bytes` gekoppelt (`>= ceil(1,33 · B_min)`); CoW-FS werden in `Micro`/`Edge`/`Regulated` fail-closed abgelehnt (`D-201`). |
| `INV-DURABILITY-1` | `MemoryOnly` ist mit Löschnachweis und mit Profil `Regulated` unvereinbar. |
| `INV-DELETE-1` | Ein `DeletionProof` entsteht ausschließlich **nach** vollzogener Bereinigung (`Purged` bzw. `Restricted` bei `LegalHold`) **und** vollständig geleerter persistenter Graph-Löschqueue für dieses Subjekt (`pending_graph_ops(subject) == 0`). |
| `INV-DELETE-3` | `erase(Purged)` meldet Erfolg nur nach beanstandungsfreiem zweistufigem `verify-erased` (§9.2). |
| `INV-KV-DELETE-1` | Löschnachweis mit kryptografischer Absicherung erfordert Subject-DEK-`CryptoShred` (`D-203`). |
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
| `INV-SEARCH-2` | Fehlt ein Signal, entsteht nie ein stilles Teilergebnis (`degraded_signals` Pflicht). |
| `INV-SEARCH-3` | Mandant, Scope, ErasureGate, Bitemporalität und Filter greifen als Pre-Scope **vor** Signalausführung und Top-`k`-Kürzung; Cache-Zustand verändert Ergebnisse nie. |
| `INV-MCP-1` | Jedes MCP-Werkzeug hat eine explizite Kategorie; Catch-all ist `CodeExecution` (fail-closed). |
| `INV-MCP-2` | `drop_collection` und `contextra_erase` lehnen ohne `confirm: true` ab (Nicht-Bool = `false`). |
| `INV-EGRESS-1` | Im Kern und Robotikprofil existiert kein Code-Pfad für Datenabfluss außerhalb von `localhost` / Unix-Socket. |
| `INV-CFG-1` | Ungültige Konfigurationskombinationen verhindern den Start fail-closed; nie stille Degradation. |

---

## 5. Speicher-Engine, Durability, Linux-I/O und RAM-Budget (`contextra-store`, `D-196`, `D-201`)

### 5.1 Transaktionsmodell und Dateiformate (`STORE_FORMAT = 8`)

- **Einziger Schreibpfad (`D-201`):** `LsmStorage::submit_commit` (atomarer `MFW5`-Einzel-Frame mit `CommitSeq` + Group-Commit, höchstens ein `fdatasync`/`fsync` je Stapel). **Soll vor 1.0:** Das noch in `crates/contextra-store/src/txn/buffer.rs` vorhandene `TxBuffer` (**Statisch geprüft**) wird ersatzlos entfernt (SSI ist bereits gemäß `D-83` entfernt). Gleichzeitige Mutationen nutzen Dokument-OCC (`ExpectedVersion::{Any, Absent, Exactly(u64)}`) und Konsolidierungs-OCC (`base_seq`); Leser nutzen lock-freie MVCC (`SnapshotGuard`).
- **`STORE_FORMAT = 8` bleibt über 1.0 und 1.1 stabil** (`crates/contextra-store/src/manifest/core.rs:28`, **Verifiziert**). Altbestände werden rein lesend mit `UnsupportedStoreVersion` abgelehnt. **Downgrade-Schutz innerhalb Format 8 (`D-201`):** `Manifest` (`MFMN`), `MFW5` und `CSG2` führen explizite `compat_flags: u32` (ignorierbar) und `incompat_flags: u32` (fail-closed: jedes unbekannte `incompat`-Bit — z. B. `boot_epoch`, `CRC-32C`, `prev_tag`-Chaining — lehnt ein älteres Format-8-Binary beim Öffnen mit `UnsupportedStoreVersion` ab). Ab 1.0 gilt Migrationspflicht für künftige Formatversionen.

| Format | Ist / Soll | Festlegung (`STORE_FORMAT = 8`) |
| --- | --- | --- |
| **WAL `MFW5`** | Verifiziert / Soll-Erweiterung | 24-B-Header, Sync `0xC7F5_A5C7`, 1-MiB-Null-Vorabfüllung (`fdatasync` im vorgefüllten Bereich, `fsync` bei Wachstum). **Soll 1.0 (`D-201`):** Recycelter WAL-Segment-Pool mit monotoner `wal_segment_epoch: u64` im Prüfsummen-Input, volle Barriere `create → pre-zero → fsync → sync_dir`, optionales Header-Flag-Bit für hardwarebeschleunigtes `CRC-32C` + End-Prüfsumme bei Frames > 4 KiB sowie `prev_tag`-AEAD-Chaining in `Regulated` (`D-203`). |
| **Aktor `ACT7`** | Statisch geprüft | CRC-32-geprüfter Aktor-Snapshot (`actor_state-*.bin`), versiegelt als `CSB1`. |
| **Segment `CSG2`** | Verifiziert / Soll-Erweiterung | 64-B-Header (`"CSG2"`, v2, `CSGE`-Ende, AEAD-Flag) für `Vector`/`Text`/`Vis`. **Soll 1.0 (`D-202`):** Persistierter 128-Bit-`analyzer_fingerprint` (BLAKE3) in Text-Segmenten (Mismatch erzwingt Rebuild) sowie mitpersistierte `MetadataIndex`- und `VisTable`-Artefakte gegen $O(N)$-Kaltstartscans. |
| **Blob `CSB1`** | Statisch geprüft | 33-B-Header + AES-256-GCM-SIV mit HKDF-Unterschlüssel je `BlobClass` (`ActorState`, `TimeIndex`, `SstIndex`, `SstBloom`, `SubjectKeys`). |
| **SSTable V5** | Statisch geprüft | 55-B-Trailer (`MFSX`), Bloom-Filter (`Xxh3_128`), verschlüsselte Schlüsselgrenzen. Hart gesplittet bei `MAX_FILE_BYTES` (`INV-ENOSPC-1`). |
| **Manifest `MFMN`** | Verifiziert / Soll-Erweiterung | Einzige Wahrheit über aktive Dateien + High-Water-Mark (`INV-WAL-TRUNC-1`). **Soll 1.0/1.1:** Persistiert `(boot_epoch: u64, last_kernel_boot_uuid: [u8; 16])` (`D-202`) und `WalCheckpoint` (`prev_tag`-Spitze). |
| **Tombstone-Manifest** | Verifiziert | Quellenstatus (`active | retired | purged | restricted`) über alle Generationen (`D-197`, `D-203`). |
| **`keys.hdr` / `install.key` / `RESERVE`** | Verifiziert | `CKH1` (Argon2id/TPM2-KEK → Store-DEK), 32-B-`install.key` (Packer-Rahmung), physisch via `fallocate(0)` allokierte `RESERVE` (`INV-ENOSPC-1`). |

### 5.2 Recovery, `fsyncgate` und Notabschaltung (`D-183`, `D-199`, `D-201`)

- **WAL-Tail-Klassifikation (Verifiziert):** `CleanEof` (weiter), `Torn` (auf letzten vollständigen Frame kürzen + melden; auch abgerissener Header ohne Nutzdaten dahinter, `D-183`), `Ambiguous` (`WalTailPolicy::Fail` Standard / `Quarantine`), `Corrupt` (`WalCorruption`).
- **Cold-Reload bei `Poisoned` (`D-201`):** Wegen Linux `fsyncgate` (`errseq_t` verwirft Dirty-Pages nach Writeback-`EIO` als clean) schließt `recover_from_poison` zwingend alle offenen FDs, verwirft den gesamten RAM-Zustand, ruft best-effort `POSIX_FADV_DONTNEED` auf und durchläuft eine vollständige Cold-Start-Recovery aus WAL und Manifest.
- **Notabschaltung (`prepare_shutdown(budget) -> ShutdownReport`, `D-199`, `D-201`):** Verbindliche Reihenfolge gegen NVMe-/eMMC-Queue-Bufferbloat:
  1. Reflexion, Compaction und HNSW-Rebuilds sofort per `CancellationToken` abbrechen (keine neuen Hintergrund-I/Os).
  2. `LifecycleState` atomar auf `Draining` setzen; neue `try_observe` ablehnen, aktive P0-Gruppe (danach P1→P3 im Budget) abschließen.
  3. Aktive WAL-Gruppe schreiben und per `fdatasync` sichern (Fehler explizit melden).
  4. Optionalen Clean-Close-Marker schreiben und `DirLock` freigeben.

### 5.3 Streaming-Compaction, Flash-Schutz und Backpressure (`D-201`)

- **Streaming-Compaction:** Tiered LSM (`min_sstables_per_tier = 4` [F], `size_ratio = 4,0` [P], `CostBasedPlanner` rein auf Zählern) arbeitet streng k-way-streaming-basiert innerhalb des Profil-Peaks (`16 / 48 / 256 MiB`) und splittet Ausgabedateien hart bei `MAX_FILE_BYTES`. Tombstones fallen erst nach `INV-COMPACT-1`.
- **Reine Rust-Merge-Operatoren:** Nur fest kompilierte, reine Operatoren (`Sum`, `Max`, `LastWriteWins`, `RepeatCounter`); kein WASM-Merge-Operator.
- **Flash- & Energieschutz:** Gestaffelte WA-Alarmgrenzen (`> 4` Micro, `> 6` Edge, `> 8` Standard/Regulated), explizites `max_physical_bytes_per_day`-TBW-Budget, `max_io_bytes_per_second`-Drosselung (`8 / 32 MiB/s` in Micro/Edge+Regulated) und Akku-Stopp unter `battery_low = 15 %` [P].
- **Backpressure (`PressureMonitor`):** `Normal` → `Elevated` (WAL ≥ 100: Reflexion pausieren, Rerank verkleinern, P3 verwerfen) → `Critical` (WAL ≥ 500: Suche auf BM25 degradieren, nur P0/P1 annehmen, Compaction drosseln, Alarm an Steuerebene).

### 5.4 Einheitlicher Lesepfad (`O_DIRECT` + S3-FIFO) & RAM-Budget (`D-196`, `D-201`)

- **Ist (Statisch geprüft):** `SstableReader` bildet SSTables auf echtem FS derzeit per `mmap` ab (`B-501`) und nutzt `SieveCacheBackend`; `FlatIndex::Page` hält `codes: Vec<u8>` und `raw: Vec<f32>` doppelt im RAM.
- **Soll vor 1.0 (`D-196`, `D-201`):**
  1. SSTables und `CSG2` werden auf `ext4`/`XFS` standardmäßig mit **`O_DIRECT`** (4-KiB-aligned) geöffnet und über einen **S3-FIFO-Block-Cache** (scan-resistent, ersetzt SIEVE) gelesen; expliziter Fallback auf `pread` + `POSIX_FADV_RANDOM` nur ohne `O_DIRECT`.
  2. Nach jedem `fsync` einer neuen SSTable/`CSG2` und nach `verify-erased`-Scans gibt `POSIX_FADV_DONTNEED` den Page Cache sofort frei (verhindert UMA-/cgroup-v2-OOM auf Jetson).
  3. **`MemoryGovernor`** (auf `BudgetLedger`) hält `Σ Teilbudgets ≤ 0,88 · max_ram_mb` ein (bei > 80 % Cache-Verkleinerung + Reflexionspause).
  4. **Vektor-Speicheroptimierung:** `FlatIndex`/`HNSW` im Profil `Micro`/`Edge` halten nur **SQ8-Codes** + Parameter im RAM (`~38,1 MiB` für 100k×384d; mit ACORN-1-Graph `≤ 72 MiB` Kappe) und laden `f32`-Rohvektoren nur für Top-`3·k`-Rescoring aus `CSG2`. `contextra-simd` ergänzt **ARM64-NEON-`u8`- und `f32_bytes`-Kerne** (derzeit nur `f32` auf `aarch64`, **Statisch geprüft**).
  5. **`contextra doctor` Hardware-Check:** Prüft `/proc/mounts` (`barrier=1`, `data=ordered`), `/sys/block/<dev>/queue/fua`, NVMe-VWC und eine reale `fsync`-Latenzprobe (Warnung bei `< 20 µs`).

---

## 6. Hybrid-Retrieval, Pre-Scope, Kalibrierung und Ingest (`D-195`, `D-202`)

Jedes Signal ist einzeln abschaltbar; **BM25-only** ist ein vollwertiger, durch `--no-default-features` verifizierter Betriebsmodus.

### 6.1 Normative Hybrid-Suchpipeline (`INV-SEARCH-1..3`, `D-202`)

1. `k ← min(k, MAX_SEARCH_K)` (`MAX_SEARCH_K = 1.000` [F]).
2. **Snapshot-Pin (`INV-SEARCH-1`):** Ein einheitlicher `CommitSeq` für alle Signale; Budget-/Deadline-Prüfung startet sofort (Ablauf in Vorphase ⇒ `seq = CommitSeq(0)`, `hits = []`, `deadline_hit = true`, `DegradedSignal::Scope`).
3. **Pre-Scope (`INV-SEARCH-3`, vor jeder Signalausführung):** Einmalige Berechnung der gültigen Slot-Menge als `RoaringBitmap`:
   $$\text{allowed} = \text{VisTable}(\text{seq}) \setminus \text{ErasureGate} \setminus \text{Superseded} \cap \text{MetadataIndex}(\Phi) \cap \text{TimeWindow} \cap \text{ValidityWindow} \cap \text{MemoryType} \cap \text{TrustMin} \cap \text{Scope}$$
   Mandanten-, Scope-, Taint- und Löschprüfungen entfallen niemals aus Zeitgründen.
4. **Parallele Signale auf `ComputePool` (mit kooperativem `DeadlineGuard`, Stride 64):**
   - **Vektorsignal (bei Query-Vektor ≠ 0):**
     - **Exakter SQ8-Crossover:** Für `|allowed| ≤ EXACT_SQ8_SCAN_THRESHOLD` (`5.000` Slots [P]) exakter SQ8-SIMD-Scan über `allowed` + `f32`-Rescoring der Top-`3·k` (`100 %` Recall, null Graph-Fragmentierung).
     - **Darüber:** `Edge` nutzt **ACORN-1** (HNSW `m = 16`, 2-Hop-Expansion zur Suchzeit, 0 RAM-Aufschlag); `Standard`/`Regulated` optional **ACORN-γ** (fester Build-Time-Parameter `γ = 2, M_β = 32`). Kein Query-Time-`gamma` in `ScopeConstraint`.
     - Vektor-Löschung mit Nachbarschaftsreparatur (`INV-VEC-DEL-1`), zweiphasiger Rebuild ab 10 % Tombstones [P], `NaN`/`±∞`/Nullvektor-Ablehnung.
   - **Textsignal (`contextra-text`):** BM25 (`k1 = 1,5`, `b = 0,75` [F]) + Block-Max-WAND (ergebnisgleich zu erschöpfend, Tie-Break `DocId`) + `search_stoppable` auf `allowed`. Deutscher Analyzer (`ß→ss`, Umlautfaltung, Komposita-Zerlegung, Kennungs-Tokenizer für Seriennummern/Frame-Namen); Fachwortschätze (`legal`/`medical`) hinter Feature `domain-vocabs` (`D-195`).
   - **Relations-/Graph-Signal (Release 1.1, §7.1):** Anker aus Anfrage oder Top-Text-/Vektortreffern; bei fehlenden Ankern `DegradedSignal` (`graph:no_anchor`), nie still.
5. **Fusion (auf `3·k` Kandidaten, Kürzung auf `k` erst danach):** Weighted RRF (`RRF_K = 60` [F], Text `0,65` / Vektor `0,35` [P]) mit `SignalContribution{raw_score, rank, rrf_contribution}`. Ab Release 1.1 optional `DiBuD` (G3-Gate: ≥ 99 % Top-10-Gleichheit bei ≥ 30 % weniger Zugriffen).
6. **Optionaler Reranker (Release 1.1, Default aus, nie in `Micro`):** Anytime-Cross-Encoder mit Deadline.
7. **Rohfeature-Kalibrierung & Abstention (Release 1.1, `D-202`):** Operiert zwingend auf vornormalisierten **Rohsignal-Features** (`top1_cosine_sim`, `top1_bm25_len_norm`, `margin_top1_top2`, `multi_signal_overlap`, optional `rerank_logit`) — **niemals** auf RRF-Rangscores. Release 1.1: statische Split-Conformal-/Platt-/PAVA-Kalibrierung (`τ_abstain = 0,35` [P]; Gate: `ECE ≤ 0,05`, `AUROC ≥ 0,80`, Falschablehnung ≤ 5 %). Online-ACI folgt erst in Release 1.2 auf ausgereiften Feedback-Kohorten.
8. **Packer (`recall`) & Prompt-Injection-Rahmung (`D-177`):** `chars_per_token = 2,5` [F], präfixstabile Anordnung (Regeln zuerst), inhaltsgebundene Marke `hex16(BLAKE3-keyed(install_key, Blocktext))`. Treffer sind stets untrusted Daten.

### 6.2 Ingest und Lokale Inferenz (`D-156`, `D-195`)

- **Chunker (`contextra-ingest`):** Einzige Zerlegungslogik (Ziel 150–250 Wörter [P], Codeblöcke/Tabellen ungetrennt). Office-/E-Mail-Extraktoren (DOCX, PDF, RTF, LaTeX, E-Mail) liegen hinter Feature `ingest-office` (im B2B-CLI an, in Robotik-Builds abwählbar). Für Roboterbeobachtungen ist die Beobachtung selbst der Chunk.
- **Lokale Inferenz (`contextra-infer-http`):** Ausschließlich `localhost` oder Unix-Socket (`INV-EGRESS-1`), Timeouts `5 s` Connect / `30 s` Request / max. 3 Retries [F]. Modellfingerabdruck je Collection (`ModelMismatch` bei Abweichung); Modellwechsel atomar über neue `GenerationId`.

---

## 7. Weltmodell (Relationen & Graph) und Deterministische Kognition (Release 1.1, `D-200`, `D-202`, `D-203`)

### 7.1 Vertikale Verschmelzung: `_ctx.relations` + `contextra-graph`

Statt zweier konkurrierender Graph-Systeme verschmilzt Contextra zwei komplementäre Ebenen über dieselbe Persistenz- und Lösch-Naht (`D-202`):
- **Ebene 1 — Engine-native Relationen (`_ctx.relations` in `contextra-engine`, im Arbeitsbaum angelegt):** Chunk-gebundene Entitäten, gerichtete Relationen, Hyperkanten (2–64 Teilnehmer, `MAX_HYPEREDGE_PARTICIPANTS = 64` [F]), bitemporales `TimeScope` (`valid_at_ms`/`known_at_ms`), `derived_from`-Lineage und flussbasiertes PathRAG (`find_paths`). Persistenz in `ChunkRecord.metadata` + In-Memory-`RelationIndex` (`RoaringBitmap` über `EngineApplier`) garantiert automatische Crash-Atomarität. **Pflicht vor Produktfreigabe (Naht 3):** `RelationIndex` MUSS `ErasureLayer` + `LayerScanner` implementieren, `LayerWitness` ausstellen und die vollständige `contextra-testkit`-Suite `c1`–`c7` bestehen.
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
1. **Steuerebenen-Ingest (`try_observe`):** Lock-freier MPSC-Ringpuffer ohne Tokio-Betretung und ohne blockierenden Mutex (`p99,9 ≤ 100 µs`). Vorab reserviert am `BudgetLedger` (≤ 8 MiB Startwert).
2. **Interne Tokio-I/O-Runtime:** Im Handle gekapselt (`1 / 2 / 4` Worker in `Micro / Edge / Standard+Regulated`) nur für WAL-Actor, Flush, Compaction und lokale HTTP-Embedder.
3. **Getrennter `ComputePool`:** Dedizierter Thread-Pool mit getrennten Semaphoren (`L1_PERMITS` vs. `L2_PERMITS`) über `tokio::sync::oneshot`. Kein Tokio-Worker rechnet Suche; kein Compute-Thread ruft `block_on` auf (`B-704`).
4. **Kooperatives `DeadlineGuard`:** Alle Suchschleifen prüfen alle `DEADLINE_CHECK_STRIDE = 64` [P] Schritte gegen `CLOCK_BOOTTIME` und liefern Anytime-Ergebnisse (`deadline_hit`, `underfilled`, `degraded_signals`).

### 8.2 P0-Coalescing, Beobachtungen und Monotones Zeitmodell (`D-187`, `D-188`, `D-202`, `D-204`)

- **Auflösung `INV-ROB-2` vs. `INV-ROB-9` (`D-187`, `D-204`):** Die reservierte P0-Hälfte (`P0_QUEUE_RATIO = 0.5`, 4 MiB von 8 MiB; Rest: P1 1,5 MiB, P2 1,5 MiB, P3 1 MiB) koalesziert identische P0-Störungsfluten je `(source_id, event_code)` (`repeat_count += 1`, `last_seen_ns`). Bei Sättigung durch *distinkte* P0-Ereignisse blockiert `try_observe` niemals, sondern liefert sofort `Rejected(ObserveRejectReason::P0Overflow)` (C-ABI: `CTX_ERR_P0_OVERFLOW`), zählt `p0_dropped_total` und löst einen lock-freien Alarm aus.
- **`Accepted(ObserveTicket)`** bedeutet RAM-Annahme; dauerhaft ist erst `ObserveOutcome::Durable(CommitSeq)`. Der Leerungs-Task ruft niemals einen Embedder auf.
- **Zeitmodell (`D-202`):** Manifest persistiert `(boot_epoch: u64, last_kernel_boot_uuid: [u8; 16])` (monotoner Epochenzähler über Neustarts). `Observation` speichert unter reserviertem Präfix `_ctx.` (`STORE_FORMAT = 8`): `{boot_epoch, boottime_ns, wall_ns: Option<i64>}` auf Basis von `CLOCK_BOOTTIME` (überlebt Suspend/Standby). `TimeIndex` im RAM (24 B/Beobachtung) mit Pflicht-Hook `TimeIndex::remap(&moved)` in `rekey_view`.
- **Deadlock-freies `erase_source` (`D-188`, `D-197`):** Queue leeren, `erased_through: CommitSeq` festhalten, deduplizierte `DocLocks`-Streifen streng aufsteigend `0..256` sperren, alle Generationen bereinigen, `mark_source_purged` setzen.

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

- **Dreistufige Schlüsselhierarchie & getrenntes Schlüsselmedium (`STORE_FORMAT = 8` stabil, `D-203`):** `KEK (Argon2id / TPM2 Signed PCR Policy + Offline-Recovery-Slot) → Store-DEK (keys.hdr) → Subject-DEK`. **`SubjectKeyRegistry` und Widerrufsliste liegen niemals im Daten-WAL oder in Daten-SSTables**, sondern in einer isoliert verwalteten Schlüsseldatei (`keys/subjects.kdb`, optional externes KMS / TPM2-NV-Index). Beim Widerruf wird der Subject-DEK entfernt und `keys/subjects.kdb` mit neuem Epoch-KEK atomar neu verschlüsselt, sodass alte Daten-Backups/Snapshots ohne das aktuelle Schlüsselmedium unlesbar bleiben.
- **Abgeleitete Daten, Mehr-Subjekt-Dokumente & `LegalHold`-Schlüssel (`D-203`):**
  - `Subject-DEK` verschlüsselt die kanonischen Dokument-/Chunk-Payloads. Geteilte Indexstrukturen (BM25-Postings, SQ8-Codes, HNSW, `RelationIndex`) sind at-rest mit dem `Store-DEK` verschlüsselt und werden bei `erase_subject` physisch bereinigt (`Purged`, verifiziert in `verify-erased` Stufe 1).
  - Dokumente mit mehreren Betroffenen (`|subject_ids| > 1`) erhalten einen eigenen **Dokument-DEK** in `keys/subjects.kdb`, sodass `erase_subject` keinen fremden Subject-DEK tangiert.
  - Beim Setzen eines `LegalHold` werden betroffene Dokumente atomar auf einen separaten **`Hold-DEK(hold_id)`** umgeschlüsselt, sodass `erase_subject` den `Subject-DEK` für alle übrigen Daten desselben Subjekts sofort vernichten kann, ohne `LegalHold`-Beweismittel unlesbar zu machen.
- **Argon2id (RFC 9106 / OWASP):** 16-B-CSPRNG-Salt, 32-B-KEK; `Micro`: `m = 19.456 KiB (19 MiB), t = 3, p = 1`; `Edge / Standard / Regulated`: `m = 65.536 KiB (64 MiB), t = 3, p = 4`.
- **AES-256-GCM-SIV:** 96-Bit-CSPRNG-Nonces, zwingende AAD-Bindung `domain_tag ‖ store_id ‖ format_ver ‖ blob_class ‖ file_id ‖ offset_or_seq`, konservative Rotation bei `AEAD_MAX_MESSAGES_PER_SUBKEY = 2^30` oder `2^36` Blöcken (1 TiB).
- **`KeyProvider` (`D-191`):** `PassphraseProvider`, `CredentialFileProvider` (fd-geprüft gegen TOCTOU, `mode & 0o077 == 0`, nicht im `data_dir`, `SameDevicePolicy`), `CallbackKeyProvider`, `Tpm2` via TPM2 Signed PCR Policies (`systemd-pcrlock` / `systemd-creds --tpm2-public-key`) + Offline-Recovery-Slot gegen OTA-Lockout.
- **WAL-`prev_tag`-Chaining:** Im verschlüsselten Betrieb (`Regulated` Pflicht) fließt der 16-B-AEAD-Tag des Vorgänger-Frames als AAD-Präfix in den nächsten Frame und wird im Manifest (`WalCheckpoint`) verankert.
- **`mlock`-Vault:** Wiederherstellung in `contextra-sys` (`4e4d6e915`) für Schlüsselmaterial.
- **Verschlüsselter Export/Import (RFC 9180 HPKE):** Envelope Encryption (`DHKEM(X25519, HKDF-SHA256)`, `HKDF-SHA256`, `AES-256-GCM`, optional Argon2id-Passphrase-Wrapping), Ed25519-signiertes Manifest; der Store-DEK verlässt das System nie. Importierte Daten starten stets mit `source_kind = Import`, `trust = Perceived` (`INV-ROB-4`).

### 9.2 Verifizierbares Löschen, Normenkonvergenz und Garantiegrenze (`D-101`, `D-197`, `D-203`)

1. **Stufen:** `Retired` (`delete`, logisch ab `CommitSeq`) → `Gated` (`erase`, sofort unsichtbar über alle Layer inkl. abgeleiteter Zusammenfassungen) → `Purged` (physische Entfernung aus allen aktiven Dateien im `data_dir` + Subject-DEK-Widerruf) bzw. **`Restricted`** (Sperrung bei gesetzlicher Aufbewahrungspflicht nach Art. 17 Abs. 3 lit. b DSGVO / DIN EN ISO/IEC 27555:2025-09).
2. **Nebenläufigkeit (`D-197`):** **Ist (Verifiziert, bekannter P0-Blocker `B-706`):** Paralleler `upsert` während `erase` desselben Dokuments geht derzeit verloren; Schließung (100-Runden-Gate, alle Generationen) ist harte Vorbedingung für Release 1.0.
3. **Zweistufiges `verify-erased` (`D-203`):** (1) Strukturelle entschlüsselte Verifikation über alle aktiven Layer (`WAL`, `MemTable`, `SSTables`, `CSG2`, `HNSW`, `Relations/Graph`, `Manifest`, `SubjectKeyRegistry`-Widerruf) inkl. Positiv-Kontroll-Selbsttest + (2) Rohbyte-/Canary-Pass auf aktiven Dateien in `data_dir` (Exit `0` bei 0 Treffern, Exit `7` bei Fund).
4. **Ed25519-`DeletionProof` v3/v4:** Erstellung erst nach `Purged`/`Restricted` (`INV-DELETE-1`) **und** vollständig geleerter persistenter Graph-Löschqueue für dieses Subjekt (`pending_graph_ops(subject) == 0`; vorher bleibt Status `EraseStage::Purging`). Bindung an `LayerWitness`-Digests, kanonisches TLV, kein Klartext, in `Regulated` hardwaregebundener Signaturschlüssel (TPM2/SE), extern prüfbar via `contextra verify-proof`.
5. **EU-Normenkonvergenz & asymmetrischer Offline-Konservatismus (DSGVO + EU AI Act Art. 12/19/26 + EU-MaschinenVO 2023/1230):**
   - Kalendarische **`RetentionClass`**: `StandardPii(max_ttl_days = 30)`, `StatutoryLog(min_retention_days: 180 / 365 / 1825)`, `LegalHold(reason_id)`.
   - **Asymmetrischer Offline-Konservatismus:** Für **Mindestfristen** (`StatutoryLog`) zählt offline nur akkumulierte `CLOCK_BOOTTIME` (konservativ: nie zu früh löschen). Für **Höchstfristen** (`StandardPii`) zählt ausgeschaltete Lagerzeit mit — daher ist für `Regulated` eine batteriegepufferte RTC oder signierter NTS-Sync Pflicht (`contextra doctor`-Gate); bei unbestätigter Wanduhr erfolgt nach Synchronisation sofortiger rückwirkender Abbau (über `boot_epoch → wall_offset`) plus eine harte `OFFLINE_PII_GRACE`-Obergrenze.
   - **PII-freies Compliance-Audit-Log:** HMAC-verkettet + Ed25519-Kettenkopf; enthält ausschließlich opake Ereignis-IDs, Software-/Modell-Fingerabdrücke, Policy-Entscheidungen, Konfidenzwerte und gesalzene Hash-Commitments, sodass Art.-17-Löschungen die 6-Monats- bzw. 5-Jahres-Auditkette nie brechen.
   - `LegalHold` führt zu `EraseStage::Restricted` (mit `Hold-DEK`-Umschlüsselung) und protokolliert `ErasureException::LegalHold` im `DeletionProof`.
6. **Garantiegrenze (verbindlich für alle Produkttexte, `D-101`, `D-193`):** Die Byte-Verifikation gilt ausschließlich für aktive Dateien im `data_dir`. **Nicht erfasst** sind Dateisystem-Journals (`ext4 jbd2`), Copy-on-Write-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-/eMMC-Wear-Leveling/FTL-Reserveblöcke, OS-Swap, Core-Dumps, Prozessspeicher bis zur Freigabe, externe Backups/Checkpoints und Caches externer Inferenzdienste. Diese Ebenen werden durch Subject-DEK-`CryptoShred` (NIST SP 800-88 Rev. 2, DIN EN ISO/IEC 27555:2025-09) risikoadäquat adressiert — **unter der expliziten Betriebsvoraussetzung**, dass das getrennte Schlüsselmedium (`keys/subjects.kdb` / KMS) nicht gemeinsam mit dem Daten-Backup archiviert wird.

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
- **Miri- und Sanitizer-Gate (`D-204`):** Miri (Stacked + Tree Borrows) ist Pflicht für Pointer-, Buffer-, Codec-, FFI-Marshaling- und Miri-fähige SIMD-Tests; für OS-Syscall-Wrapper (`contextra-sys`), `contextra-ffi` und native AVX2-/AVX-512-/NEON-Kernels treten ASan + UBSan + TSan + `strace`-`fsync`-Nachweis + reale `x86_64`/ARM64-Differenztests hinzu.

### 10.2 Release-Gates (A, B, C)

#### Gate A — Release 1.0 (Verified Core & Compliance Bridge)

| # | Kriterium | Pflichtwert | Entscheidung / Backlog |
| --- | --- | --- | --- |
| A-1 | Stromausfall-Gate, Byte-Offset-Vollmatrix | 0 verlorene, 0 halbe Commits | `D-183` / `B-42`, `B-52` |
| A-2 | Zero-Panic (`R-1`), Unsafe (`R-2`), Ring (`tests/arch`), Determinismus (`D-185`), CRA-SBOM (`R-7`) | alle grün (inkl. Rot-Probe `R-12`) | `D-185`, `D-203` / `B-44` |
| A-3 | Nebenläufiges `upsert`/`erase` & vollständige Generationen | 100 Runden ohne Verlust, 0 Reste | `D-197` / `B-706`, `B-703` |
| A-4 | Einheitlicher `O_DIRECT`/S3-FIFO-Lesepfad & `INV-ENOSPC-1` | 0 `mmap` im Default, `ENOSPC`-Erase auf `ext4` grün, CoW-FS abgelehnt | `D-196`, `D-201` / `B-501` |
| A-5 | R1-Baseline (`r1-measure`), Kaltstart, RSS & SQ8-Edge-Budget | Kaltstart ≤ 5 s (Ziel ≤ 2 s), Edge-RSS ≤ 512 MiB (100k×384d), ARM64-NEON-`u8` grün | `D-184`, `D-195`, `D-201` / `B-43` |
| A-6 | Suche blockiert Tokio-Executor nicht (`ComputePool`) & Pre-Scope-Retrieval | Executor-Timer läuft unter Last; 100 % Recall im SQ8-Crossover | `D-198`, `D-202` / `B-704` |
| A-7 | Compliance-Krypto & Löschen | Getrenntes Schlüsselmedium `keys/subjects.kdb` (`CryptoShred`), `Hold-DEK`, zweistufiges `verify-erased`, Ed25519-`DeletionProof` extern prüfbar, PII-freies Audit-Log, `LegalHold`→`Restricted`, HPKE-Export, `KeyProvider` ohne Eingabe | `D-191`, `D-203` / `B-49` |
| A-8 | Soak & 30-Tage-Stress-Replay (`A-11a`) & Doku-Gate (`R-13`) | 10/10 `doctor` ohne Befund; 30-Tage-MCAP-/Stress-Replay ohne Regression; `docs_consistency.py` grün | `D-182`, `D-195` / `B-40` |

#### Gate B — Release 1.1 (Physical-AI-Profil, C-ABI, Weltmodell & Kognition)

| # | Kriterium | Pflichtwert | Entscheidung / Backlog |
| --- | --- | --- | --- |
| B-1 | Suchfrist unter Last (L1 ≤ 20 ms / L2 ≤ 100–500 ms auf R1/R2) | p99-Überschreitung ≤ 5 ms, Task-Auslauf ≤ 10 ms, kein L1-Rückstau | `D-186` / `B-45` |
| B-2 | `try_observe` bei blockiertem `fsync` & P0-Coalescing | `p99,9 ≤ 100 µs`, Loom ohne verlorenes Ticket, `CTX_ERR_P0_OVERFLOW` bei Sättigung | `D-187`, `D-204` / `B-46` |
| B-3 | Geordnetes Herunterfahren (`prepare_shutdown`) | Hintergrundstopp zuerst, priorisierte Leerung im Budget, 0 hängende Tickets | `D-199`, `D-201` / `B-46` |
| B-4 | Zeitordnung (`boot_epoch`, `CLOCK_BOOTTIME`) & `erase_source` | Reihenfolge stabil über Suspend/Reboot/±10a; 0 Byte-Reste unter parallelem Ingest | `D-188`, `D-202` / `B-47` |
| B-5 | C-ABI (`contextra-ffi`) & ROS-2-Actions | ASan/LSan/UBSan grün, `[profile.release-ffi]` (`panic = "unwind"` + Compile-Gate), 0 Panics über FFI (`CTX_ERR_PANIC`), `ctx_emergency_wipe` vernichtet alle Slots, ROS-2-Replay grün | `D-190`, `D-204` / `B-48` |
| B-6 | Kalibrierung, Weltmodell, Kognition & Checkpoints | Rohfeature-Kalibrierung (`ECE ≤ 0,05`, Abstention `AUROC ≥ 0,80`, Falschablehnung `≤ 5 %`), Graph-Gate (`Δ nDCG@10 ≥ +0,02`), Konsolidierung Stufe 1 (`≥ 5×` Verdichtung, `≤ 3 %` Rekonstruktionsfehler, Lösch-Default-Kaskade), `RelationIndex` + `GraphErasure` `c1`–`c7` grün, Checkpoints mit `E-9`-Sperre | `D-200`, `D-202`, `D-203` |
| B-7 | Feldvalidierung (`A-11b`, G4) | ≥ 14–30 Tage Replay realer Pilotpartner-Logs ohne Regression | `D-195` |

#### Gate C — Release 1.2 (Schatten-Adaptivität & Großskalierung)

- Jedes Modul in `contextra-adapt` (Velocity-PI: Überschwingen ≤ 20 %, Einschwingzeit ≤ 10 Samples; JSD+Catoni-CUSUM: ≤ 1 Fehlalarm / 7 Tage; Cholesky-LinUCB/FC-TS: ≥ 20 % Ersparnis bei ≤ 1 Pp Qualitätsverlust über ≥ 1.000 Entscheidungen mit 95-%-Bootstrap-CI > 0 via IPS; ≤ 2 % CPU) besteht G3 + G4 (≥ 14 Tage Schattenbetrieb) gegen die feste Baseline (`Cascade`).
- DiskANN (`RAM ≤ max_ram_mb`), RaBitQ (Recall-Verlust ≤ 0,01 bei ≥ 4× kleinerem RAM als SQ8), Stufe-2-Konsolidierung + GASP (-50 % unbelegte Aussagen) bestehen je ihr eigenes G3-/G4-Gate.

---

## Anhang A: Verbindliche Kernkonstanten (einzige Quelle: `contextra-types`, `R-14`)

| Name | Typ | Wert | Status | Begründung |
| --- | --- | --- | --- | --- |
| `STORE_FORMAT` | `u32` | `8` | `[F]` | Eingefroren über 1.0 und 1.1 (`D-175`). |
| `MAX_SEARCH_K` | `usize` | `1_000` | `[F]` | Öffentliche API-Suchgrenze (`LOCAL_MAX_SEARCH_K = 10_000` intern). |
| `MAX_INGEST_DOC_BYTES` | `usize` | `10 MiB` | `[F]` | Harte Rohdokument-Grenze vor dem Chunker (`contextra-ingest`). |
| `MAX_RECORD_BYTES_MICRO / EDGE / BASE` | `usize` | `256 KiB / 1 MiB / 4 MiB` | `[F]` | Profilabhängige Record-Grenze (`<= 0,25 · WAL_SEGMENT_BYTES`, `D-201`). |
| `MAX_VISITED_NODES` | `usize` | `10_000` | `[F]` | BFS-/Graph-Obergrenze. |
| `MAX_HYPEREDGE_PARTICIPANTS` | `usize` | `64` | `[F]` | Obergrenze je Hyperkante. |
| `MAX_FILE_BYTES_MICRO / EDGE / BASE` | `u64` | `4 / 16 / 64 MiB` | `[F]` | Harte Dateigrößen-Kappe für `INV-ENOSPC-1` (`D-201`). |
| `WAL_SEGMENT_BYTES_MICRO / EDGE / BASE` | `u64` | `2 / 8 / 32 MiB` | `[F]` | Recycelte WAL-Segmentgrößen (`D-201`). |
| `ERASE_RESERVE_MIN_MICRO / EDGE / BASE` | `u64` | `16 / 64 / 192 MiB` | `[F]` | `≥ ceil(1,33 · B_min)` für garantierte `ENOSPC`-Umschreibung (`D-201`). |
| `EXACT_SQ8_SCAN_THRESHOLD` | `usize` | `5_000` | `[P]` | Kostenbasierter Crossover auf exakten SQ8-Bitmap-Scan (`D-202`). |
| `DEADLINE_CHECK_STRIDE` | `usize` | `64` | `[P]` | Kooperative Abbruchprüfung in allen CPU-Suchschleifen (`D-204`). |
| `P0_QUEUE_RATIO` | `f64` | `0.5` | `[F]` | Reservierte P0-Hälfte mit Coalescing + `CTX_ERR_P0_OVERFLOW` (`D-204`). |
| `AEAD_MAX_MESSAGES_PER_SUBKEY` | `u64` | `1 << 30` | `[F]` | Konservative Key-Rotation-Schwelle für AES-256-GCM-SIV (`D-203`). |
| `ARGON2_MEM_KIB_MICRO / EDGE` | `u32` | `19_456 / 65_536` | `[F]` | RFC-9106-/OWASP-Speicherhärte ohne Micro-OOM (`D-203`). |
| `RRF_K` | `f64` | `60.0` | `[F]` | Reciprocal Rank Fusion Konstante. |
| `BM25_K1` / `BM25_B` | `f64` | `1.5` / `0.75` | `[F]` | Standard-BM25-Parameter. |
| `HNSW_M` / `EF_CONSTRUCTION` / `EF_SEARCH` | `usize` | `16` `[F]` / `200` `[P]` / `64` `[P]` | `[F]/[P]` | HNSW-/ACORN-Basisparameter. |
| `DECAY_DELETE_THRESHOLD` | `f64` | `0.05` | `[F]` | Zerfallsschwelle für Retire-/Verdichtungskandidaten. |
| `CHARS_PER_TOKEN` | `f64` | `2.5` | `[F]` | Konservative Tokenschätzung (Deutsch + Kennungen). |
| `DEFAULT_TEXT_WEIGHT` / `DEFAULT_VECTOR_WEIGHT` | `f64` | `0.65` / `0.35` | `[P]` | Standard-RRF-Gewichte. |
| `PRESSURE_WAL_ELEVATED` / `CRITICAL` | `usize` | `100` / `500` | `[P]` | Backpressure-Schwellen der WAL-Warteschlange. |
