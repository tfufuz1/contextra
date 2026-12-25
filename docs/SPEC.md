# Contextra – Master-Spezifikation (v10.3 — Löschkette zuerst, `O7 Single-Truth-8R`)

*Stand: 2026-12-21 · Code-Basis: `HEAD 82611d4e0` · Entscheidungsregister: [`docs/ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) (Rev. 25, aktiv `D-180` bis `D-211`) · Technische Implementierungsspezifikation: [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md)*

*Neu in v10.3 (`D-224`): Die Löschkette hat oberste Priorität, mit verbindlichen Kriterien „keine Reste“ (§9.2.1) und Gate A-9. Physical AI und Release 1.1 samt Gate B sind zurückgestellt, ohne Zusage.*

*Historie v10.2 (`D-211`): Finaler Speicherkern-Entscheid **O7 — Single-Truth-8R** mit VoI-gegatetem Stufenpfad (Phase 0 bis Phase 4). Reduziert Format 8 (`STORE_FORMAT = 8`, `MANIFEST` v3) auf `MFW5`-WAL und `SSTable V5` als alleinige Datenwahrheit, entfernt die `CSG2`/`ACT7`-Doppelpersistenz ersatzlos, führt Lethe/FADE-Tombstone-Compaction, ersetzbare `IndexCache`-Dateien (`Z-9`: `MandatorySync` vs. `RankingAsync`), synchronen `0-tokio`-Store-Kern (`CommitActor`/`CommitTicket` + `RankedMutex`) sowie Laufzeit-Kernel-Feature-Detection für JetPack 6.x (Linux 5.15) und JetPack 7.x (Linux 6.8) ein. Revidiert `D-207 §1.5` auf die dreistufige Entscheidungsregel (`Single-Truth-8R` → bedingtes `Blob-V6` → bedingter Fallback `O2 Format 9S`), aktualisiert Normenreferenzen auf NIST SP 800-88 Rev. 2 (26.09.2025) und EDPB Guidelines 02/2025 v2.0 (07.07.2026) und stellt das Recall-Gate von 128d-i.i.d.-Zufallsvektoren auf geclusterte/reale Embeddings um.*

*Historie 2026-12-19 (`D-210`, Konsolidierung Tiefenaudit `D-NEU-1..12`): Schließt `INV-DELETE-2`, `INV-LOG-4/5`, `INV-PUB-3`, `INV-RECOVER-3`, `INV-DELETE-6`, `INV-IDEM-2`, `INV-KEY-1`, `INV-CAP-1`, `INV-SCRUB-1`, `INV-MIG-1`, `INV-ROLLBACK-1`, `INV-BACKUP-1`, `INV-LOCK-2` und `INV-CLOCK-1`; korrigiert `ERASE_RESERVE_MIN_*` auf `20 / 72 / 264 MiB` (`B-8`), `KeyVersion` auf mutierende `CommitSeq` (`B-4`, ABA-frei), Writer-Wasserstand-Idempotenz (`D-NEU-7`), 10-Bit-Blocked-Bloom (`B-9`), `RecordKind::Pad` (`Z-2`), `MandatorySync`/`RankingAsync` + `engine_applied_seq`-Klammerung (`Z-9`) sowie das externe `ErasureLedger` (`B-5`).*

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

1. **`docs/SPEC.md`** (diese Datei, v10.3) — einziger stabiler Architektur-, Produkt- und Engineering-Vertrag für eingebettetes DSGVO-RAG.
2. **`docs/ENTSCHEIDUNGEN.md`** — Index der Einzelentscheidungen unter `docs/entscheidungen/` (`D-180` bis `D-230`), ergänzt durch die verbindliche technische Implementierungsspezifikation [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md) (Rang unter dieser SPEC). Ältere Kennungen sind vergeben, ihr Herleitungstext ist entfernt; Nachweis in [`docs/entscheidungen/00-historische-kennungen.md`](entscheidungen/00-historische-kennungen.md).
3. **`capabilities.toml`** — Ringe, Reifegrade, Unsafe-Inseln und erlaubte Kanten (`may_depend_on`), erzwungen durch `tests/arch`.
4. **`BACKLOG.md`** in der Wurzel (Regeln, crate-übergreifende Verträge) und je Crate (`D-194`). Keine `PLAN.md`-, `HANDOFF.md`- oder Schatten-Auditdateien.
5. **Code am HEAD mit grünen Tests** sowie die automatisch generierte **`docs/WORKSPACE_MAP.md`**.
6. **Beschreibend:** `README.md` (Wurzel und je Crate), `CLAUDE.md`, `tools/README.md`.
7. **Informativ (nicht normativ):** `docs/research/` (Index [`docs/research/INDEX.md`](research/INDEX.md)), `evidence/`.

Generierte Detailberichte (Interface-Spezifikation, Coupling-Report) werden **nicht** eingecheckt, sondern nach `target/reports/` oder in das git-ignorierte `docs/kontext/` geschrieben (`D-119`; `python3 tools/ctx.py doku`).

---

## 2. Produktauftrag, Architektur und Profile (`D-171`, `D-192`, `D-195`, `D-200`, `D-224`)

### 2.1 Mission und Produktversprechen

Contextra ist eine **eingebettete, crash-sichere, budgetgebundene Wissens-, Retrieval- und Retrieval-Engine in Rust** für lokales DSGVO-RAG auf genau einem gehärteten Speicherkern. **Oberste Priorität hat die sichere, stabile und vollständige Löschung ohne Reste (§9.2.1, `D-224`).**
Einsatz: B2B-OEM, Kanzleien, Kliniken, Mittelstand. Deutsche und mehrsprachige Volltextsuche (BM25), optionale Vektorsuche, verifizierbare physische Löschung (`Purged`), Subject-DEK-`CryptoShred` und extern prüfbare Ed25519-Löschnachweise, vollständig offline. Physical AI: zurückgestellt, keine Zusage (`D-224`).

**Sechs verbindliche Produktversprechen:**
1. **Crash-sicher:** Jeder Commit ist genau ein atomarer Log-Frame mit monotoner `CommitSeq` (`INV-COMMIT-1`). Nach Stromausfall startet der Store konsistent (`INV-RECOVER-1`).
2. **Budgetgebunden:** RAM (`max_ram_mb`), CPU-Fristen, Flash-Schreibvolumen (`WA`, TBW) und I/O-Bandbreite sind hart begrenzt.
3. **Nie im Regelkreis (`INV-ROB-1`):** Contextra steuert keine Aktoren und liegt niemals im Pfad einer Sicherheitsfunktion.
4. **Erklärbar & deterministisch:** Jedes Ergebnis trägt Herkunft, Zeit, Vertrauensstufe und Signal-Provenienz; gleiche Eingabe + Zustand + Seed liefern bytegleiche **Rankings über den kanonischen Pfad** (`i32`-Akkumulation im SQ8-Bulk-Scan + feste, FMA-freie 8-Bahn-`f64`-Reduktion im Top-`3·k`-Rescoring, Tie-Break `(distance.total_cmp, slot)`). Die schnellen `f32`-SIMD-Distanzkernel selbst sind **nicht** Teil der Bitgleichheitszusage (`D-208`).
5. **Nachweisbar löschbar:** Physische Entfernung aus aktiven Dateien in `data_dir` plus Subject-DEK-`CryptoShred` und extern prüfbarer Ed25519-`DeletionProof` innerhalb der klar dokumentierten Garantiegrenze (§9.2).
6. **Offline (`INV-EGRESS-1`):** Kein Netzwerkport im Kern, keine Cloud-Pflicht, kein Cloud-Egress-Pfad im gesamten Kern.

### 2.2 Vier kanonische Erweiterungsnähte (`D-200`)

Alle fachlichen und wiederhergestellten historischen Funktionen binden ausschließlich an diese vier Schnittstellen an (erzwungen durch `tests/arch`):

1. **Persistenz-Naht (`CommitApplier` + `_ctx.`-Präfix):** Alle Zustände (Dokumente, `_ctx.*`-Beobachtungen, `_ctx.relations`, Graph-Batches, Konsolidierungs-Provenienz, `RetentionPin`, versionierte Adaptivitätszustände) laufen ausschließlich als `CommitRequest` durch den einen Schreibweg des Stores (heute `LsmStorage::submit_commit`, Soll `Store::commit`). Nur Schlüssel gehen einen eigenen Weg nach `keys/` (§9.1). `EngineApplier` übernimmt bestätigte Commits in RAM-Sichten. Index-Dateien speichert die Engine über den Port `IndexCache`. Neue Fachfelder brauchen kein neues Plattenformat. Kein 2PC, kein Seitenpfad.
2. **Lese- und Frist-Naht (`QueryScope` + `SearchBudget` + `SearchLimiter`):** Kein Modul greift direkt auf den Store zu. Jeder Lesezugriff pinnt genau einen `CommitSeq` (`INV-SEARCH-1`), erhält die vorab berechnete `allowed: RoaringBitmap` (`D-202`) und prüft kooperativ `DeadlineGuard` alle `DEADLINE_CHECK_STRIDE = 64` [P] Schritte.
3. **Lösch- und Nachweis-Naht (`ErasureLayer` + `LayerScanner` + Provenienz-Kaskade):** Jedes zustandsbehaftete Modul implementiert `ErasureLayer` + `LayerScanner` und besteht `c1_idempotence` bis `c7_gate_respect` in `contextra-testkit`. Abgeleitete Artefakte (Relationen, Entitäten, Konsolidierungs-Zusammenfassungen) tragen zwingend Quellen-Provenienz (`derived_from` / `provenance_docs`).
4. **Fassaden- und Profil-Naht (`I-FAS-2`-Sub-Handles + `DeploymentProfile`):** `Contextra` bleibt auf ≤ 20 Methoden begrenzt (`crates/contextra/tests/api_surface.rs`). Domänen-APIs werden über geborgte Sub-Handles exponiert: `observations()`, `relations()`/`graph()`, `maintenance()`, `compliance()`.

### 2.3 Auflösung der sechs Zielkonflikte

| Zielkonflikt | Verbindliche Lösung |
| --- | --- |
| **1. Checkpoints vs. Art. 17 DSGVO** | `contextra-checkpoint` bleibt hinter Feature `checkpoint` (Default aus) bis zur Implementierung der Tombstone-Restore-Sperre (`E-9`) und eines `WitnessLayer::Checkpoints`-Scanners. In `Regulated` sind unbereinigte Hardlinks im `data_dir` verboten. |
| **2. Konsolidierung & Graph vs. Art. 17 DSGVO** | Harte Provenienzpflicht (`derived_from` / `provenance_docs`). `erase` sperrt betroffene Ableitungen in `Gated` sofort und **löscht alle transitiven Ableitungen** als sicheren Default (`D-203`); deterministische Neuberechnung von Stufe-1-Zentroiden läuft ausschließlich nachgelagert im Hintergrund. Auto-Extraktion ist in `Regulated` aus. |
| **3. Wanduhr (Audit/TTL) vs. Offline-BootClock** | Ordnung, `TimeIndex` und kognitiver Decay nutzen ausschließlich `CommitSeq` bzw. `(boot_epoch, CLOCK_BOOTTIME)` (`INV-ROB-5`, `D-202`). Kalendarische Rechtsfristen nutzen `RetentionClass` mit **asymmetrischem Offline-Konservatismus** (§9.2): Mindestfristen zählen offline nur akkumulierte `CLOCK_BOOTTIME` (nie zu früh löschen), Höchstfristen erfordern in `Regulated` eine batteriegepufferte RTC oder NTS-Sync (`contextra doctor`-Gate) plus rückwirkenden Abbau nach Zeitsync. |
| **4. Office-Ingest & Wortschätze vs. Edge-Footprint** | Optionale Cargo-Features `ingest-office` (`contextra-ingest`) und `domain-vocabs` (`contextra-text`): im B2B-CLI/MCP standardmäßig an, im schlanken Edge-Build per `--no-default-features` abwählbar (`D-195`). |
| **5. Cloud-Egress-DLP vs. Offline-Garantie** | Striktes Egress-Verbot (`INV-EGRESS-1`) im Kern. Optionales B2B-Cloud-Sanitisierungs-Gateway nur als separates Ring-4-Crate (`contextra-egress-guard`, Release 1.2+), nie im Dependency-Graphen des Kerns. |
| **6. Adaptivität vs. Determinismus & Sicherheit** | Vollständige Isolation in Ring-3-Crate `contextra-adapt` (Release 1.2, Feature aus, ≤ 2 % CPU), verpflichtender Schattenmodus (`INV-ROB-8`), harte Klemmen, korrigierte Mathematik (`D-204`) und automatischer Rückfall auf feste Baselines. |

### 2.4 Release-Stufen, Lieferform und Lizenz (`D-171`, `D-172`, `D-195`)

- **Release 1.0 („Verified Core & Compliance Bridge“ — Gate A):** Messbar gehärteter, synchroner `0-tokio`-Speicherkern **`O7 — Single-Truth-8R`** (`D-211`, `STORE_FORMAT = 8`, `MANIFEST` v3, `MFW5`-WAL + `SSTable V5` als alleinige Wahrheit, `CSG2`/`ACT7` entfernt, Lethe/FADE-Compaction, `IndexCache` mit `Z-9`, bedingter Escape-Hatch `Blob-V6`, bedingter Fallback `Format 9S` nach `D-207 §1.5`) auf Linux (`x86_64`, `aarch64`), samt `O_DIRECT` + S3-FIFO (mit Laufzeit-Kernel-Detection für Linux 5.15/6.8+ und `BufferedNoCache`-Fallback nach `EXP-3`), `INV-ENOSPC-1` (`ERASE_RESERVE_MIN = 20/72/264 MiB`) + CoW-FS-Sperre, kaltem Neuladen nach Sync-Fehlern und geordnetem Herunterfahren; SQ8-in-RAM + `f32`-Nachbewertung direkt aus `SSTable V5` + ARM64-NEON-`u8`, Pre-Scope-Retrieval + SQ8-Crossover + ACORN-1 + RRF, getrenntes Schlüsselmedium `keys/subjects.kdb` + Subject-DEK-`CryptoShred` + zweistufiges `verify-erased` + Ed25519-`DeletionProof` v4 + PII-freies Audit-Log + `RetentionClass`/`LegalHold` (`Hold-DEK`) + HPKE-Export + `mlock` (`≤ 512 KiB`) + CRA-SBOM (CycloneDX 1.6).
- **Release 1.1 (Physical-AI-Profil, C-ABI, Weltmodell und Kognition):** Zurückgestellt, keine Zusage (`D-224`). Die §§7 und 8 bleiben als Entwurf stehen.
- **Release 1.2 („Schatten-Adaptivität & Großskalierung“ — Gate C):** `contextra-adapt` (Velocity-PI, Homöostat, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, Online-ACI, IPS, Replicator), DiskANN (Vamana), RaBitQ, Konsolidierung Stufe 2 + GASP-Grounding, KV-Cache/KIVI (neuer Port in `contextra-ports`), `contextra-py`, optionales Ring-4-`contextra-egress-guard`.
- **Lizenzmodell (`D-172`, `D-195`):** **Ist (Statisch geprüft):** Dual-Licensing `AGPL-3.0-only OR LicenseRef-Contextra-Commercial` ([`LICENSE`](../LICENSE), [`COMMERCIAL.md`](../COMMERCIAL.md)): AGPLv3 oder kommerzielle OEM-Lizenz nach schriftlicher Vereinbarung, dazu eine gebührenfreie Startup-/Pilot-Evaluierungslizenz. Fassungen vor der Umstellung bleiben unter `MIT OR Apache-2.0` nutzbar.
- **Dauerhafte Nicht-Ziele:** Echtzeitsteuerung/Aktorik (`INV-ROB-1`), Rohsensor-/Audio-/Video-Verarbeitung, In-Process-LLM-Inferenz im Kern, WASM-Merge-Operator, Legacy-2PC, wählbare Storage-Backends (`redb`/`sled`; `redb` dient nur als Vergleich in Tests und als Rückfall nach `D-207` Abschnitt 1.5), GUI, eigene Benutzerverwaltung, Cloud-Egress im Kern, Rechtsberatung.

### 2.5 Einsatzprofile (`DeploymentProfile`, `D-192`, `D-201`, `D-207`)

Jedes Profil erfüllt streng $\sum \text{Teilbudgets} \le 0{,}88 \cdot \text{max\_ram\_mb}$ (≥ 12 % Sicherheitsmarge) sowie `INV-ENOSPC-1`: $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min,\text{neu}} \rceil$ mit $B_{\min,\text{neu}} = \lceil 1{,}15 \cdot (2 \cdot \text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 2 \cdot C_{\max}) \rceil$ (deckt im Ein-Segment-Löschschritt nach sofortigem `Kind 4`-Abwurf gleichzeitig 1 umgelagertes `Kind 2`-Segment, 1 neuen `KeyRun`-Shard, 1 neues Log-Segment und 2 Checkpoints $C_{\max} = 1/3/4\text{ MiB}$, `B-8`). Ungültige Kombinationen werden in `ContextraBuilder::build()` fail-closed abgelehnt (`INV-CFG-1`); Überschreibungen dürfen Grenzen nur verschärfen. Die Tabelle ist **Soll**: Im Code existiert bisher nur `Standard` ohne diese Grenzen.

| Eigenschaft | `Micro` (1.1+) | `Edge` | `Standard` / `Base` | `Regulated` |
| --- | --- | --- | --- | --- |
| Referenzhardware | R0 (Cortex-A, 1 GB, eMMC) | R2 (Jetson Orin NX 16 GB, NVMe) | R1 (x86_64 IPC, ≥ 16 GB, NVMe) | R1 / R2 (Pflege, Klinik, öffentl. Raum) |
| Hartes `max_ram_mb` | `128 MiB` (`97` geplant, `112` Grenze) | `512 MiB` (`332` geplant, `450` Grenze) | `4.096 MiB` (`2.232` geplant, `3.604` Grenze) | wie `Standard` |
| Zeigertabelle (aktiv + eingefroren) | `2 MiB` | `8 MiB` | `64 MiB` | `64 MiB` |
| Umlagern und Indexbau, Spitze | `8 MiB` | `32 MiB` | `128 MiB` | `128 MiB` |
| S3-FIFO Cache (`O_DIRECT`) | `16 MiB` (`2` Shards) | `64 MiB` (`8` Shards) | `512 MiB` (`32` Shards) | `512 MiB` (`32` Shards) |
| Vektor-RAM-Kappe (nur SQ8 + Topologie) | Flat SQ8 (`≤ 28 MiB`, Ziel `≤ 50k×384d ≈ 18,3 MiB`) | SQ8 + ACORN-1 (`≤ 72 MiB`, `100k×384d`) | SQ8 + ACORN-1 (`≤ 512 MiB`, `≤ 500k×384d`) | wie `Standard` |
| `MAX_FILE_BYTES` `[F]` | `4 MiB` | `16 MiB` | `64 MiB` | `64 MiB` |
| `LOG_SEGMENT_BYTES` `[F]` | `2 MiB` | `8 MiB` | `32 MiB` | `32 MiB` |
| `MAX_RECORD_BYTES` `[F]` | `256 KiB` | `1 MiB` | `4 MiB` | `4 MiB` |
| `erase_reserve_bytes` `[F]` | `≥ 20 MiB` (`B_min = 14 MiB`) | `≥ 72 MiB` (`B_min = 53 MiB`, Empf. `80 MiB`) | optional (`≥ 264 MiB` wenn an) | **`≥ 264 MiB` (Pflicht, `B_min = 194 MiB`, `B-8`)** |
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

**Zweiphasiges Boot-Budget (`Micro`):** Argon2id (`19 MiB`) läuft zwingend in Phase 1 (*vor* Allokation von Block-Cache, Zeigertabelle, Vektor-Index und Umlagerungspuffer) und gibt seinen zeroizten Arbeitsbereich frei, bevor die Steady-State-Strukturen (`≤ 112 MiB`, `20 MiB` Reserve) allokiert werden. Größere Rohdokumente (`MAX_INGEST_DOC_BYTES = 10 MiB`) werden vor dem Commit zwingend im Chunker in Records `≤ MAX_RECORD_BYTES` zerlegt.

---

## 3. Architektur, Ringe, Workspace-Topologie und EPAG (`D-200`)

Die verbindliche, automatisch aus `cargo metadata` erzeugte Übersicht aller Workspace-Mitglieder, Abhängigkeiten und Cargo-Features steht in **[`docs/WORKSPACE_MAP.md`](WORKSPACE_MAP.md)** (**Verifiziert**).

### 3.1 Ring-Modell (`capabilities.toml`, geprüft durch `tests/arch`)

Abhängigkeiten zeigen ausschließlich in denselben oder einen niedrigeren Ring (`INV-LAYER-1`). Ring 0 ist frei von `tokio` in normalen `[dependencies]` (`INV-LAYER-2`). `unsafe` ist ausschließlich in den Unsafe-Inseln erlaubt (`INV-UNSAFE-1`: `contextra-sys`, `contextra-simd`, ab 1.1 `contextra-ffi`); alle anderen Crates tragen `#![forbid(unsafe_code)]`.

| Ring | Crates (Ist-Stand & Ziel) | Rolle | Release |
| --- | --- | --- | --- |
| **Ring 0** | `contextra-types` | Domänentypen, IDs (`DocId` 64-Bit, `D-206`; `TenantId` ohne `Default`), `ContextraError`, `DeploymentProfile`, `SearchBudget`, `DetMap`, `DecayFunction`, alle Kernkonstanten (einzige Quelle) | 1.0 |
| **Ring 0** | `contextra-ports` | Traits: `Clock`, `BootClock`, `DeadlineTimer`, `Rng`, `Vfs`, `Embedder`, `CommitApplier`, Soll `KvRead`, `KvCursor`, `CommitSink` (+ `CommitHandle`), `IndexCache`, `BackupSource` (ersetzen `StorageEngine`, `D-207`, `D-209`; Dateizugriff bleibt bei `Vfs`, `D-217`), `ErasureKernel`, `ErasureLayer`, `LayerScanner`, `LayerWitness`, `GroundingValidator`, `MetricsSink` | 1.0 |
| **Ring 0** | `contextra-sys` | **Unsafe-Insel 1:** `fsync`, `fdatasync`, `sync_dir`, `DirLock`, Soll `O_DIRECT` mit ausgerichteten Puffern, `POSIX_FADV_DONTNEED`, `preallocate`, `statfs` (CoW-Prüfung), `CLOCK_BOOTTIME`/`boot_id`, `mlock` | 1.0 |
| **Ring 0** | `contextra-simd` | **Unsafe-Insel 2:** Distanzkerne (`f32`, `f32_bytes`, `u8`/SQ8) für AVX2, AVX-512, ARM64-NEON, Scalar mit Laufzeit-Dispatch | 1.0 |
| **Ring 0** | `contextra-crypto` | AES-256-GCM-SIV, HKDF, Argon2id, `KeyProvider`, `SubjectKeyRegistry`, Ed25519-`DeletionProof`, Key-Commitment, Audit-HMAC, HPKE (RFC 9180), Zeroize | 1.0 |
| **Ring 0** | `contextra-vector` | Flat-SQ8 (+ `f32`-Nachbewertung aus dem Log-Record), SQ8-Quantisierer, HNSW, ACORN-1, `AdaptiveEf` (1.1), DiskANN & RaBitQ (1.2) | 1.0 |
| **Ring 0** | `contextra-text` | BM25 (erschöpfend über `allowed`), `search_stoppable`, deutscher/englischer Analyzer + Kennungs-Tokenizer, Feature `domain-vocabs` | 1.0 |
| **Ring 0** | `contextra-graph` | CSR-Graph, gewichtetes Forward-Push-PPR, Hyperkanten, Leiden, Konnektivität, Edge-Reinforcement, `GraphErasure` (Feature `graph`, 1.1) | 1.1 |
| **Ring 1** | `contextra-store` | **Ist:** LSM, WAL `MFW5`, Segmente `CSG2`, SSTable V5, Manifest, S3-FIFO-Cache, `BudgetLedger`. **Ziel 1.0 (`D-211` `Single-Truth-8R`):** `MFW5`-WAL + `SSTable V5` als einzige Wahrheit, `MANIFEST` v3 + `DurableFileWitness`, Lethe/FADE-Compaction, `IndexCache` (`Kind 4`), synchroner `CommitActor`/`MaintActor`, `0 tokio`/`ahash`/`rand`/`memmap2`, `<= 30.000 Prod-LoC` (`Format 9S` nur bedingter Fallback `O2` nach `D-207 §1.5`) | 1.0 |
| **Ring 1** | `contextra-checkpoint` | Sicherung und Wiederherstellung auf Basis der Store-Checkpoints + externes signiertes `ErasureLedger` als Restore-Sperre (`E-9`, Feature `checkpoint`, 1.1; Fan-in prod = 0, **Soll bei Format-9S-Neubau:** Integration in `contextra-store::backup`) | 1.1 |
| **Ring 2** | `contextra-ingest` | Einziger Chunker, Beobachtungsvalidierung, Feature `ingest-office` (PDF/DOCX/RTF/LaTeX/E-Mail) | 1.0 |
| **Ring 2** | `contextra-infer-http` | Lokale HTTP-/Unix-Socket-Embeddings (`localhost`-only, `INV-EGRESS-1`) | 1.0 |
| **Ring 3** | `contextra-engine` | Collections, Dokumentmodell, `EngineApplier`, Pre-Scope-Hybridsuche, Fusion (RRF/`DiBuD`), Rohfeature-Kalibrierung/Abstention, Packer, Löschkette, `_ctx.relations` + PathRAG, Habituation, Decay, Konsolidierung, `ClmScratchpad` | 1.0 / 1.1 |
| **Ring 3** | `contextra-adapt` | Velocity-PI, Homöostat, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, Online-ACI, IPS, Replicator (Feature-gegatet, Schattenmodus) | 1.2 |
| **Ring 4** | `contextra`, `contextra-cli`, `contextra-mcp`, `contextra-ffi` (1.1) | Öffentliche Fassade (`I-FAS-2` ≤ 20 Methoden + Sub-Handles), CLI, Stdio-MCP-Server, **Unsafe-Insel 3** C-ABI (`contextra-ffi`, 1.1) | 1.0 / 1.1 |
| **Tooling** | `contextra-testkit`, `tests/arch`, `tests/e2e`, `contextra-bench`, `storebench` | Fehlerinjektion, Crash-Enumeration, Architektur-Gates, E2E-Abnahme, Benchmarks/Replay | 1.0 |

### 3.2 Verifizierte Ist-Bestandsaufnahme & EPAG-Wiederherstellung (`D-200`)

Alle 23 historischen Referenz-Commits (Kategorie B) sowie 16 von 17 Kategorie-C-Algorithmen wurden am 2026-12-16 im lokalen Git-Repository **statisch geprüft**; einzig **Habituation** existiert nicht in der Git-Historie und wird im Clean-Room neu implementiert.

- **Kategorie A (im `HEAD`, verdrahten/optimieren):** `ACORN` (`contextra-vector`), `SQ8` (Dual-RAM auf SQ8-resident + `f32`-Nachbewertung aus dem Log umstellen), `AdaptiveEfStateMachine` (derzeit `#[cfg(test)]`), `BM25`/`search_stoppable` (`contextra-text`), `BootClock`/`DeadlineTimer`/`DecayFunction`, laufender `_ctx.relations`-Pfad (`contextra-engine`), `contextra-graph` (10.545 LOC, `ahash` → `DetMap`), `contextra-checkpoint` (erst nach `E-9`).
- **Kategorie B (verifizierte Git-Anker, EPAG-Portierung):** Ed25519 `DeletionProof` v3/v4 (`ea157f1cb`, `a11f9e579`, `5b213a3b8`), WAL-Verkettung (`b44620591`, `be04a41a5`, `e86159566`; nur Testvektoren, die Log-Kette aus `D-207` ersetzt sie), `ScopeKeyring` (`5eb77c97d`), `mlock`-Vault (`4e4d6e915`), Hyperkanten (`ba8a1832b:archiv/v0/crates/contextra-graph/src/hyperedge.rs`), Maintenance/Konsolidierung (`ce6505785`, `fed037d62`, `6d35858ff`, `30eec4fb5`), Kantenverstärkung/Widerspruch (`278ca40ca`, `a8f95726a`), `ClmScratchpad` & `StateGraph` (`4efb4ced3`, `33c14ae49`), `contextra-adapt` (`ba8a1832b`, `a6021318e`, `6ad439d27` — mathematisch korrigiert nach `D-204`).
- **Kategorie C (verifizierte Git-Anker in `ba8a1832b` / `076a9882e` / `d7d9de6f2`, EPAG):** `platt.rs`, `isotonic.rs`, `conformal.rs`, `dibud/`, `transitivity_veto.rs`, `path_rag/`, `community.rs` (Leiden), `catoni` (`drift.rs`), `replicator.rs` (`d7d9de6f2`), `quantize_rabitq.rs`, `diskann/`. **Clean-Room:** `habituation`.
- **EPAG-Regel:** Isolierte Entnahme (**Extract**, nur bei < 500 LOC isolierbarem mathematischem Kern mit Tests, sonst Clean-Room) → Härtung auf `R-1`/`R-3`/`R-5` (**Purify**) → Anbindung nur über die 4 Nähte (**Adapt**) → Freigabeleiter `G0`–`G5` (**Gate**).

---

## 4. Engineering-Regeln (`R-1`–`R-14`) und Invariantenregister

### 4.1 Engineering-Regeln

- **R-1 Zero-Panic & kein stilles Verwerfen (`D-85`, `D-93`, `D-204`):** **Ist (Verifiziert):** Workspace-Lints und `-F`-CI-Gate verbieten `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock`, `await_holding_refcell_ref` und `string_slice` workspace-weit. **Soll vor 1.0:** Parser, Codecs, Kryptografie und Budget-Accounting nutzen strikt `checked_*`/`saturating_*`-Arithmetik (`clippy::arithmetic_side_effects`). Kein stilles Verwerfen (`Result::ok`, `unwrap_or_default` über `clippy.toml` eingeschränkt).
- **R-2 Unsafe-Inseln & Geheimnisse (`E-57`, `D-190`):** `#![forbid(unsafe_code)]` überall außer `contextra-sys`, `contextra-simd` und `contextra-ffi` (1.1). Jeder `unsafe`-Block trägt `// SAFETY:`. Schlüsseltypen implementieren weder `Clone`, `Default` noch `Serialize`, nur geschwärztes `Debug`, und `ZeroizeOnDrop`.
- **R-3 Determinismus & Cross-ISA (`D-185`, `D-208`):** Zeit ausschließlich über `Clock`/`BootClock`, Zufall über `Rng` (`OsRng` nur in Allowlist für Krypto/Salts). Keine `std::collections::HashMap`/`HashSet` in Entscheidungslogik; stattdessen `DetMap`/`DetSet` (fester Seed) oder `BTreeMap` (Pflicht bei ausgaberelevanter Iteration und unbegrenzten Fremdschlüsseln). Gilt auch für `contextra-graph` (`B-44`). **Cross-ISA (`x86_64 == aarch64`):** SQ8-Bulk-Scans akkumulieren bit-exakt in `i32`; Top-`3·k`-`f32`-Rescoring nutzt eine feste, FMA-freie `f64`-Reduktion, sodass Rankings über AVX-512, AVX2, NEON und Scalar bit-identisch sind.
- **R-4 Durable Write (`D-84`, `D-109`, `D-207`):** Die Sync-Aufrufe liegen in `contextra-sys` (`fsync`, `fdatasync`, `sync_dir` → `DirSyncStatus`, `DirLock`); die atomare Folge `write_atomic` ist Teil des `Vfs`-Ports und nutzt sie. Nach echtem `sync_*`-Fehler ist der Handle `Poisoned` — kein zweiter `fsync`-Versuch (`fsyncgate`, `D-201`). **Ist:** Segmentdateien entstehen in `staging/` und werden unter `FLUSH_MUTEX` veröffentlicht. **Soll:** Dateien mit einmaligen Namen werden gesichert (`fsync`, `sync_dir`) und erst durch den Superblock sichtbar; `DurableFileWitness` erzwingt die Reihenfolge (`INV-PUB-1`, `INV-PUB-2`).
- **R-5 Vollständige Lock-Ordnung (`D-112`, `D-204`, `D-207`, `D-211`):** Kein `.await` unter synchronem Lock. **Ist (Verifiziert):** `crates/contextra-store/src/lsm/lock_order.rs` prüft im alten Kern 12 Store-Ränge unter `debug_assertions`. **Soll vor 1.0:** Der Rang ist ein Typparameter (`RankedMutex<T, RANK>`, Rust 1.89 inline `const { assert!(RANK > HELD) }`); eine falsche Reihenfolge übersetzt nicht (`INV-LOCK-1`). Datei-I/O unter Lock ist im Store nur unter `MANIFEST` (bzw. `PUBLISH` im 9S-Fallback) erlaubt. Verbindliches `LOCK_INVENTORY` für `Single-Truth-8R`:
  `0 ROOT → 5 DOC_STRIPES (Engine, nur bis Gated) → 10 LANES → 20 FLUSH_COMPACT → 30 MANIFEST → 40 VIEW (Prod lockfrei via ArcSwap) → 50 KEYS → 60 PINS → 65 PENDING_DEL (0 Lock über I/O) → 70 CACHE_SHARD → 80 TICKET`.
- **R-6 Fehlerdesign & Typ-Invarianten (`D-110`, `D-208`):** `size_of::<ContextraError>() <= 24` (**Verifiziert**), neue Varianten nur am Ende, vollständiges Mapping auf Fehlerklassen (`Input`, `Config`, `Io`, `Corruption`, `Capacity`, `Deadline`, `Policy`, `Internal`). Maßgeblich ist die Abbildung im Code (`D-206`): `ErasureError::Busy` → `Overloaded`, `InsufficientSpace` → `ReadOnlyDegraded`. `ErasureError::Io` trägt PII-freie strukturierte Fehlerstufen (`ErasureIoStage`) plus optionales `errno` ohne Dateipfade oder Nutzdaten. JSON-Fehler tragen nie Eingabewerte. Reservierte Null-IDs werden als Typ ausgeschlossen (`EntityId(NonZeroU64)`).
- **R-7 Lieferkette & CRA-Gate (`D-203`):** Gepinnte Toolchain (`rust-toolchain.toml`, Rust 1.89.0), `--locked` überall, `cargo deny check` + `cargo audit` (0 Advisories, 0 Ban-/Lizenzverstöße) sowie automatische **CycloneDX-1.6-SBOM** (`cargo cyclonedx`) je Release-Artefakt.
- **R-8 Prüfsummen (`D-207`, `D-209`, `D-NEU-1`, `D-NEU-3`):** BLAKE3 für Dateidigests, Superblock (`H`/`M`), Frame-Kette `K` (über `prev_chain ‖ store_id ‖ seg_id ‖ off ‖ frame[0..64] ‖ (rec_seq_i ‖ X_i)`) und Art-2-Record-MAC `M_rec` (adressgebunden, verschlüsselt keyed mit `Store-DEK`, unverschlüsselt mit `"CTX-MREC-PLAIN-V9"`). `XXH3-64` (`X`) je Record nutzt **rein `store_id`-abhängigen Seed** ohne Offset und nullt `commit_seq`/`X`/`M_rec` im Input (vorberechenbar im Aufrufer, bitgleich über FADE-Umlagerungen); **Recovery berechnet `X` verpflichtend über alle Rumpfbytes neu (`INV-LOG-4`)**. CRC-32 IEEE nur für den 60-B-Frame-Kopf und den alten Kern. CRC-32C wird nicht eingeführt.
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
| `INV-DELETE-2` | **Sofortige Löschwirkung (`D-209`):** Das Löschgate liegt nicht in der unveränderlichen `StoreView`, sondern wird bei jedem Zugriff live geprüft (eine `Relaxed`-Atomic-Last im Schnellpfad), sodass `erase` auch laufende Snapshots sofort erfasst. |
| `INV-DELETE-3` | `erase(Purged)` meldet Erfolg nur nach beanstandungsfreiem zweistufigem `verify-erased` (§9.2). |
| `INV-DELETE-6` | Nie bestätigte Bytes hinter einem Log-Abriss werden beim Öffnen per `ftruncate(o) + fsync` entfernt und unter `INV-DELETE-5` fristgebunden umgelagert; `Purged` und `DeletionProofV4` entstehen erst nach `unlink + sync_dir`, `st_nlink == 1`, `FileLease::is_released() == true` (0 offene Alt-FDs) und abgeschlossenem `subjects.kdb`-Altslot-Nachlauf (`D-NEU-4`, `D-NEU-6`, `D-NEU-10`, `B-2`). |
| `INV-LOG-4` | `XXH3-64` (`X`) nutzt den rein `store_id`-abhängigen Seed mit genulltem `commit_seq`/`X`/`M_rec`; `K` bindet `(rec_seq_i ‖ X_i)`; Recovery berechnet `X` über alle Rumpfbytes jedes Records neu (`D-NEU-1`, `D-NEU-3`). |
| `INV-LOG-5` | Kein Commit-Frame wird vor `fdatasync` des 4-KiB-`SegmentHeader` geschrieben; beweisbar unbestätigte Torn-Activation-Header werden ohne Wiederverwendung ihrer `SegmentId` entfernt (`D-NEU-2`). |
| `INV-PUB-3` | Jedes neu angelegte Verzeichnis bis einschließlich `parent(data_dir)` wird vor erster Bestätigung per `sync_dir` gesichert; ein kryptografisch valider neuerer Superblock-Slot fällt bei defektem/fehlendem Checkpoint niemals still auf den älteren Slot zurück (`D-NEU-6`). |
| `INV-RECOVER-3` | `reload_cold()` nach Sync-Fehler liest das Log-Ende ausschließlich über verifiziertes, nicht auf gepuffertes I/O zurückfallendes `O_DIRECT` (ausgeschlossen: `tmpfs`, `overlayfs`, `virtiofs`, `FUSE`, `NFS`, `ZFS`, `btrfs`, `ext4 data=journal`); sonst bleibt der Store fail-closed `Poisoned` (`D-NEU-5`, `B-7`). |
| `INV-IDEM-2` | Jeder registrierte Writer `(writer_id, writer_epoch)` besitzt einen persistenten, raten- und zeitunabhängigen Sequenz-Wasserstand samt `last_batch_hash` (`D-NEU-7`; erweitert `INV-IDEM-1`). |
| `INV-KEY-1` | Index-Schlüssel in Ring 1 sind generische, geordnete, opake Struktur-Schlüssel (`≤ MAX_KEY_BYTES = 128 B`); Ring 3 kodiert sie binär und PII-frei (`doc_key` gehasht per `BLAKE3-128`, nie Klartext). At-rest sind alle `KeyRun`-Blöcke und Record-`key_box`-Bereiche unter `Store-DEK`-AEAD geschützt (`D-NEU-8` + Ring-3-Vertrag). |
| `INV-CAP-1` | Jede im RAM oder Checkpoint wachsende Struktur (`MAX_LIVE_KEYS`, `KEYRUN_MAX_BASE_SHARDS`, `POINTER_TABLE_HARD_CAP` inkl. gepinnter Pfadkopien, Snapshots, Writer, Register, Retention-Pins, Boot-Epochen, Löschjobs, ApplyQueue) trägt eine harte Profil-Obergrenze und lehnt vor Disk-I/O typisiert ab (`D-NEU-9`). |
| `INV-SCRUB-1` | Versiegelte Segmente werden zyklisch ohne Flash-Schreibverschleiß per `O_DIRECT + RWF_DONTCACHE` geprüft; defekte `Kind 3/4`-Dateien heilen aus dem Log, defekte `Kind 1/2`-Wahrheitssegmente werden persistent markiert und fail-closed isoliert (`D-NEU-11`). |
| `INV-MIG-1` | Formatmigrationen laufen ausschließlich Side-by-Side ohne Veränderung der Quelle; `min_reader_format` und `incompat_flags` verhindern Downgrades fail-closed (`D-NEU-12`). |
| `INV-ROLLBACK-1` | `boot_epoch` steigt bei jedem `boot_id`-, `last_host_fingerprint`- (VMGenID/FS-UUID), Crash- oder `CLOCK_BOOTTIME`-Rücksprung; bei aktivem `HW_ROLLBACK_ANCHOR` scheitern ältere Datenträgerstände mit `RollbackDetected` (`D-NEU-12`). |
| `INV-BACKUP-1` | Daten-Backups schließen `keys/` und `Kind 4`-Caches zwingend aus; Wiederherstellung mit `manifest.ckpt_seq < effective_erased_through` (inkl. extern signiertem `ErasureLedger` bei Totalverlust) ist ohne Pre-Open-Löschreplay in `RestoreSanitizing` fail-closed gesperrt (`B-5`). |
| `INV-LOCK-2` | Einzige Verzeichnissperre ist `.dirlock` (`flock(2)`, `O_CLOEXEC`, kein Unlink beim `Drop`, prozesslokales `(st_dev, st_ino)`-Register); `overlayfs` und `virtiofs` werden fail-closed abgewiesen (`B-7`). |
| `INV-CLOCK-1` | Rückzugs-Löschfristen (`INV-DELETE-5`) nutzen eine Dual-Frist aus Wanduhr (`WallTrust >= Rtc`, Drift `≤ 1 h`) und akkumulierter `CLOCK_BOOTTIME` (`BootClockMap`), damit RTC-lose Edge-Geräte Löschpflichten nicht aussetzen (`B-6`). |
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
| `INV-CUTOVER-1` | Ein Cutover zwischen Pin und Sicht erzeugt weder leere Scopes noch unbegrenzte Retries (Multi-Generationen-`ViewSlotCell` mit `MAX_PINNED_GENERATIONS = 8` → `Err(Overloaded)`, 0 Locks im Lese-Fastpath, `D-208`, `D-211`). |
| `INV-VIEW-2` | **Sichtvollständigkeit und Sichtkosten (gilt für den Zielentwurf Format 9S, `D-209`):** Alles, was ein Lesezugriff braucht (`visible_seq`, `generations`, Zeigertabelle, Schlüsselläufe, Datei-Handles), liegt im publizierten `Arc<StoreView>`; ein Leser berührt danach keinen weiteren gemeinsam veränderlichen Zustand. Die Zeigertabelle ist strukturteilend, sodass eine Publikation `O(k · log32 n)` kostet und nicht `O(n)`. Einzige Ausnahme ist das Löschgate: Es wird je Zugriff live geprüft, damit `erase` auch für laufende Snapshots sofort wirkt (`INV-DELETE-2`). |
| `INV-SEARCH-2` | Fehlt ein Signal, entsteht nie ein stilles Teilergebnis (`degraded_signals` Pflicht). |
| `INV-SEARCH-3` | Mandant, Scope, ErasureGate, Bitemporalität und Filter greifen als Pre-Scope **vor** Signalausführung und Top-`k`-Kürzung; Cache-Zustand verändert Ergebnisse nie. |
| `INV-MCP-1` | Jedes MCP-Werkzeug hat eine explizite Kategorie; Catch-all ist `CodeExecution` (fail-closed). |
| `INV-MCP-2` | `drop_collection` und `contextra_erase` lehnen ohne `confirm: true` ab (Nicht-Bool = `false`). |
| `INV-EGRESS-1` | Im Kern existiert kein Code-Pfad für Datenabfluss außerhalb von `localhost` / Unix-Socket. |
| `INV-CFG-1` | Ungültige Konfigurationskombinationen verhindern den Start fail-closed; nie stille Degradation. |
| `INV-CFG-2` | Es gibt keine Store-Konfiguration ohne Profil. |

---

## 5. Speicher-Engine, Durability, Linux-I/O und RAM-Budget (`contextra-store`, `D-196`, `D-201`, `D-207`, `D-211`)

**Lesehilfe (`D-211`).** Die verbindliche 1.0-Zielarchitektur ist **`O7 — Single-Truth-8R`** (`STORE_FORMAT = 8`, `CURRENT_MANIFEST_VERSION = 3`, detailliert in [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md)): Format 8 (§5.1) wird auf `MFW5`-WAL und `SSTable V5` als alleinige Datenwahrheit reduziert, `CSG2`/`ACT7` und `use_mmap` werden ersatzlos entfernt, `MANIFEST` v3 (`BLAKE3`-Digests + `DurableFileWitness`) übernimmt die atomare Publikation, Lethe/FADE-Compaction + `keys/subjects.kdb` sichern `K-07`, ersetzbare `IndexCache`-Dateien (`Kind 4`, `Z-9`) entkoppeln Indizes, und ein synchroner `0-tokio`-Kern (`CommitActor`/`MaintActor`/`RankedMutex`) schließt `K-04`. Die Abschnitte §5.2 bis §5.6 beschreiben darüber hinaus den **bedingten Fallback `O2` (`Format 9S`)**, der ausschließlich bei Eintritt einer Umkehrbedingung aus `D-207 §1.5` / `D-211` gebaut wird (Byte-Layouts in [`D-207`](entscheidungen/D-207-store-kern.md) §3.6). Bei reinem `AB-5`-Verstoß (`Block-WA ≥ 6,0×` mit bestandenem `AB-6`) greift zuvor der inkrementelle Escape-Hatch `Blob-V6` (`docs/SPEC-IMPL-8R.md` §11.2).

### 5.1 Ist-Stand am HEAD (`STORE_FORMAT = 8`, Verifiziert / Statisch geprüft)

- **Schreibweg:** `LsmStorage::submit_commit` schreibt je Commit einen `MFW5`-Frame, sichert Gruppen mit einem `fdatasync` und wendet sie auf MemTable und Engine-Sichten an. Am `HEAD 79acc8d51` umgesetzt (`D-208`): `WAL_ZERO_BUF_BYTES = 4 KiB` in `lsm/actor.rs:1414` (vermeidet die ~16×-Large-Folio-Verzerrung auf Linux ≥ 6.16) + Hintergrund-Pre-Warming für Segmentrotation (`9f7752f15`), `EraseReserve::fill()` via `fallocate(0)` (`427667c71`, `B-548` erledigt: `lsm/reserve.rs:82` nutzt `sync_written`, `d109`-Gate grün), 128-B-`CachePadded`-Shards für `BlockCache` und `BudgetLedger` (`9af012a9d`), PII-freies `ErasureIoStage` + `flush_mutex`-Synchronisation (`3c768ac10`) sowie der HNSW-Klippen-Fix `search_into >=` / `RECALL_EF_FLOOR = 128` / `calibrate_ef` (`c04fc47a4`).
- **WAL-Ende (`D-183`, `B-551`):** `MFW5` Version 2. Jeder Frame nennt die Grenze, die vor seinem Schreibvorgang mit `fsync` bestätigt war. Schaden davor, in einem abgelösten Segment oder eine Lücke zwischen Segmenten ist `WalCorruption`; Schaden in der letzten Gruppe folgt der `WalTailPolicy` und steht im `OpenReport`. **Restgrenze:** Schaden an der letzten bestätigten Gruppe, auch an einem einzelnen Frame ohne Folgeframe, ist nicht von einem abgerissenen Schreibvorgang zu unterscheiden. Er wird gemeldet, nicht verhindert; ist die Gruppe vollständig genullt, bleibt er unbemerkt.
- **Ablage:** Inhalte liegen doppelt vor, als SSTable V5 und als `CSG2`-Segment. Das Manifest (Magic `CMAN`, lesbare Altform `MFMN`) verweist auf beide.
- **Vorgaben im Code:** `use_mmap = false`, `S3FifoCacheBackend`, `WalTailPolicy::Quarantine`, `erase_reserve_bytes = 0`, `reject_cow_fs = false`. `SstableReader` nutzt noch kein `O_DIRECT` (`B-546`, Double Buffering). Eine Dateigrößen-Kappe gibt es nicht.
- **Bekannte Schwächen & verifizierte Codebefunde (`HEAD 79acc8d51`):**
  - **Manifest/Doppelpersistenz:** Das Manifest kann auf eine fehlende Datei zeigen (`B-511`); reale Format-8-Geräte-WA bei `grp = 1` liegt bei ~6,0–6,1× (`D-208`).
  - **Behobene Regressionen (am Code verifiziert):** `pending.rs:307–328` filtert `removed_rel` vor dem Entfernen aus `st.entries` gegen `failed_parents` (frühere S1-Regression aus `3c768ac10` geschlossen); `wps_erase_segments.rs:657` prüft auf `ErasureError::IoStage { stage: Unlink, .. }`.
  - **Quarantäne & I/O-Fehlerpfade (`B-55c` Rest, Statisch geprüft):** `quarantine_first_seen` liegt nur im RAM (`erasure/mod.rs`); `write_atomic_with` hat noch keine eigene Ergebnisklasse „ersetzt, Sync offen“; `pending.rs` retried ohne Backoff; `lsm/recovery.rs` meldet `sync_dir`-Fehler nicht im `OpenReport` und synct Zwischenverzeichnisse nicht bis zur Wurzel.
  - **Dateisystem-Klassifikation (`B-7`, Statisch geprüft):** `contextra-sys/src/fsclass.rs` kennt weder `overlayfs` (`0x794c7630`) noch `virtiofs` (`0x6a656a63`); `lsm/recovery.rs:32` mappt `SysFsClass::Tmpfs => FsClass::Local`.
  - **Loom & Oberfläche:** `contextra-store/src/lib.rs:62–112` blendet unter `cfg(contextra_loom)` fast den gesamten Store aus (`Z-1`); `api_surface.rs:30–66` hat real **17 Methoden + 2 freie Funktionen**.
- **Aktueller Prüfstand (Abnahme `B-539`, Stand 2026-12-19):**
  - **Historische Baseline (17.12.2026):** 5/5 Power-Loss-P6-Tests, 753 Store-Tests über 6 Läufe, 11.244 echte `fsync`/`fdatasync`-Syscalls (`strace`), 50 `SIGKILL`-Zyklen (4.788 quittierte Writes, 0 Verluste) **Verifiziert**.
  - **Aktueller Stand (`AB-1` formal noch NICHT bestanden):** Die am `HEAD 79acc8d51` gelaufenen Store-Suiten sind grün (`lib` 297 ok / 1 ignoriert, `core` 399 ok / 7 ignoriert inkl. `wps_erase_segments`, `b511_*`, `b526_*`, `fault` 23/23, `b526` 25/25 unter CPU-Last). **Noch nicht gelaufen:** Loom, `differential`, `stress`, `txn`, `p6_full_*`, 20× nebenläufig, Fuzzer (1 h), `AB-2` (Sanitizer, Miri), `AB-3` (`SIGKILL`/LazyFS) und `AB-4` bis `AB-6`.
- **Umbauregel (`D-211` `O7 — Single-Truth-8R`):** Format 8 wird in Phase 3 (`docs/SPEC-IMPL-8R.md`, `WS-4`/`WS-5`) auf `Single-Truth-8R` (`STORE_FORMAT = 8`, `MANIFEST` v3, `MFW5`-WAL + `SSTable V5` als alleinige Wahrheit, `CSG2`/`ACT7`/`use_mmap` entfernt, `0 tokio` im Store) reduziert. Vor Release 1.0 werden ältere `MANIFEST` v1/v2-Bestände fail-closed mit `UnsupportedStoreVersion` abgelehnt; ab Release 1.0 gilt Side-by-Side-Migrationspflicht (`INV-MIG-1`). Fremd-Engines (`O4`) und `redb`-Hybride (`H1`/`H3`) sind ausgeschlossen; `F2` bleibt ausschließlich schlafender Notfall-Fallback in `D-207 §1.5`.

### 5.2 Zielarchitektur-Verträge (`Single-Truth-8R` & bedingter Fallback `O2 Format 9S`)

Die folgenden Architekturprinzipien (insbesondere `Z-9`-Sichtklassentrennung, `IndexCache`, synchroner `0-tokio`-Store mit zwei eigenen Threads) gelten für **`Single-Truth-8R`** (`D-211`, [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md)) **und** den bedingten Fallback **`O2 Format 9S`** (`D-207 §3`). Die Format-9S-spezifischen Datenstrukturen (Wert-Log `CFR9`, `KeyRunShard`s, `store.sb`/`ckpt-<id>.cckp` in §5.2 Nr. 1–3 und §5.3) werden **ausschließlich** bei Eintritt einer Umkehrbedingung nach `D-207 §1.5` / `D-211` gebaut.

1. **Wert-Log als einzige Wahrheit.** Jeder Commit ist ein Frame im anfügenden Log. Jeder Inhalt steht genau einmal auf der Platte; Text und `f32`-Vektor liegen im selben Record.
2. **Schlüsselindex mit Zeigern.** Eine Zeigertabelle im RAM, höchstens vier Delta-Läufe und eine Basis auf der Platte. Einträge zeigen auf einzelne Records. Werte bis 128 Byte ohne Personenbezug liegen direkt im Index.
3. **Superblock als einziger Publikationspunkt.** `store.sb` hat zwei 4-KiB-Plätze und zeigt auf `ckpt-<id>.cckp`. Dateien tragen einmalige Namen und sind unsichtbar, bis ein Platz umschaltet. Es gibt kein Manifest und kein `rename`.
4. **Indizes sind Cache (zwei Sichtklassen, `Z-9`, verbindlich für `Single-Truth-8R` und `Format 9S`).** Text, Vektor, Graph, Metadaten, Relationen und Sichtbarkeit werden gespeichert, aber nie vorausgesetzt. Fehlt eine Datei oder passt ihr Digest oder Fingerabdruck nicht, öffnet der Store trotzdem und baut die Schicht aus der autoritativen Wahrheit (`SSTable V5` in `8R`, Wert-Log in `9S`) nach (`INV-CACHE-1`). Sicherheitsrelevante Caches (`IndexKind::Visibility`, `IndexKind::Metadata` inkl. ACL/Taint, `IndexKind::Relation`) bilden die Klasse **`MandatorySync`** und werden bei Fehlen oder `derived_rebuild_needed() == true` **synchron vor dem ersten Treffer** rekonstruiert (sonst `hits = []` + `DegradedSignal::SecurityIndexRebuilding`); nur `Text`, `Vector` und `Graph` (`RankingAsync`) bauen asynchron auf `ComputePool` L2 nach (`INV-CACHE-2`).
5. **Keine stille Lockerung (`INV-CACHE-2`, `Z-9`):** Sichtbarkeit, Rechte, Taint und Löschsperren sind vollständig, bevor der erste Treffer herausgeht. Such-Snapshots klemmen auf `min(snapshot.seq(), engine_applied_seq)` (`DegradedSignal::IndexCatchingUp` bis Gleichstand). Die persistente Graph-Löschqueue (`INV-DELETE-1`) liegt im Wert-Log, nicht in ableitbaren `Kind 4`-Caches.
6. **Zwei eigene Threads.** Ein Commit-Thread schreibt das Log, ein Wartungs-Thread versiegelt, lagert um und veröffentlicht. Der Store hängt nicht von `tokio` ab.

**Wahrheit:** Log-Segmente, Löschsperren und Zähler im Checkpoint, Schlüssel unter `keys/`. Alles andere ist ableitbar.

### 5.3 Dateien und Formate (Bedingter Fallback `O2`, Zielformat 9S — für aktives `Single-Truth-8R` gilt [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md) §4–§7)

| Datei | Inhalt | Schutz |
| --- | --- | --- |
| `store.sb` | zwei Plätze: Generation, `store_id`, Verweis auf den Checkpoint, `boot_epoch`, `last_boot_id`, `last_host_fingerprint` (VMGenID/FS-UUID), `erased_through`, `min_reader_format`, `rollback_anchor_kind`, `hw_rollback_counter`, Scrub-Zähler, Schließzustand | BLAKE3-256 (`H`), dazu keyed BLAKE3 (`M`, `0..224`) bei Verschlüsselung |
| `ckpt-<id>.cckp` | Dateiliste mit Digest & Shard-Grenzen, Nachspielpunkt, Zähler (inkl. `live_keys`), Collections, Löschsperren, `WriterIdempotencyTable` (64 B/Writer), Uhren-Zuordnung (`BootClockMap`), Cache-Liste, `RetentionPins`, `ScrubState` (≤ `MAX_FILE_BYTES`) | BLAKE3-256, Wert auch im Superblock |
| `log-<id>.cseg` | Segmentkopf und Frames; Art „Log“ (`Kind 1`) oder „umgelagert“ (`Kind 2`, Hot/Cold) | BLAKE3-128-Kette `K` über `prev_chain`, `store_id`, `segment_id`, Offset, Frame-Kopf und `(rec_seq_i ‖ X_i)` (`INV-LOG-4`); Art 2 zusätzlich adressgebundenes `M_rec` (auch unverschlüsselt) |
| `idx-<id>.cseg` | Bereichs-partitionierte `KeyRunShard`s (`Kind 3`, `≤ 6/10/16`, 10-Bit-Blocked-Bloom) oder `IndexCache` (`Kind 4`, `MandatorySync`/`RankingAsync`) | Prüfsumme (`XXH3-64`) bzw. `Store-DEK`-AEAD je 4-KiB-Block (inkl. Fence-Block) |
| `keys/` | `keys.hdr`, `subjects.kdb` mit zwei Plätzen (3-Phasen-Rotation mit `open()`-Nachlauf) | AEAD, Epochen-Schlüssel; **nie** im Daten-Backup (`INV-BACKUP-1`) |
| `RESERVE`, `.dirlock` | Platzreserve (`20 / 72 / 264 MiB`, `B-8`), Verzeichnissperre (`flock(2)`, `O_CLOEXEC`, `INV-LOCK-2`) | – |

- **Frame:** 64-Byte-Kopf (inkl. `writer_id`/`writer_epoch`/`writer_seq`, `0` Zusatzbytes), Records (mit `RecordKind::Pad = 0` bis 4-KiB-Grenze bei Rest `≤ 512 B`, `Z-2`), 16-Byte-Kette `K`. Die Kette bindet den Kopf und `(rec_seq_i ‖ X_i)` der enthaltenen Records, nicht deren Rumpfbytes (`D-209`, `D-NEU-1`). **Recovery berechnet `X` verpflichtend über alle Rumpfbytes neu (`INV-LOG-4`).** Der Kopf trägt `durable_seq`, die höchste beim Schreiben bereits bestätigte `CommitSeq`. Eine Gruppe endet an einer 4-KiB-Grenze; bestätigte Seiten werden nie überschrieben (`INV-LOG-1`).
- **Record:** Einheit des Lesens und Verschlüsselns. Der 104-Byte-Kopf nennt `CommitSeq`, Collection, Generation, `subject_id`, Quelle, `dek_id`, Boot-Epoche (`u64`), Boot-Zeit, `index_key_hash` (`BLAKE3-128`), `XXH3-64` (Seed **nur `store_id`**, `commit_seq = 0`, `X = 0`, `M_rec = 0` im Input — daher vom Aufrufer vorberechenbar und bei FADE unverändert übertragbar, `D-209`, `D-NEU-3`) und in Art-2-Segmenten den adressgebundenen `BLAKE3-128`-Record-MAC (`M_rec`, verschlüsselt mit `Store-DEK`, unverschlüsselt mit `"CTX-MREC-PLAIN-V9"`). Verschlüsselte Records mit eigenem `Subject-DEK` trennen **`key_box`** (`Store-DEK`) vom Wert-Chiffrat (`KEY_SEPARATE_AEAD = 1`, typisch 280 B Overhead; `dek_id == 0` 248 B, `D-NEU-8`). Fachfelder bleiben `_ctx.`-Metadaten.
- **Schlüssel im Index (`INV-KEY-1`, `D-NEU-8` + Ring-3-Vertrag):** Ring 1 (`PointerTable`, `KeyRunShard`) speichert generische, lexikografisch geordnete, opake Struktur-Schlüssel (`SmallKey ≤ MAX_KEY_BYTES = 128 B`, at-rest unter `Store-DEK`-AEAD) — das wahrt `KvCursor`, `seek`, Präfix-Kompression und strikte Ring-Trennung (kein `col_id`/`ns`-Sonderformat im Store). Ring 3 (`contextra-engine::record`) kodiert diese Schlüssel zwingend **binär und PII-frei** (`col_id_be ‖ gen_be ‖ slot_be` für Slots; `col_id_be ‖ tag ‖ BLAKE3-128(index_key_mac_key, doc_key)` für Manifeste — Klartext-`doc_key` liegt ausschließlich im Record).
- **Versionierung:** Unbekannte `incompat_flags` (inkl. `WRITER_IDEM`, `ORDERED_KEYRUN`, `HW_ROLLBACK_ANCHOR`), `min_reader_format > supported` oder unbekannte Pflichteinträge im Checkpoint führen fail-closed zu `UnsupportedStoreVersion` (`INV-MIG-1`). Nach Ende von Welle 1 ändert sich ein Feld nur mit neuer Formatnummer, ab Release 1.0 gilt Side-by-Side-Migrationspflicht.

### 5.4 Schreiben, Gruppen und Idempotenz (Soll)

- **Schreibspuren P0–P3:** P0 wird sofort geschrieben (oder mit optionalem `p0_coalesce_us`-Fenster / Überschreiben im Ring für `Latest-Value-Register`). P1 bis P3 werden höchstens `GROUP_WINDOW_US_MAX = 250` **Mikrosekunden** oder bis 16 Einträge gesammelt [P]; ein Solo-Schreiber wartet `0 µs`, gesammelt wird erst ab `≥ 2` parallelen Schreibern (`D-209`). Ein Achtel jeder Gruppe ist für niedrigere Spuren reserviert [P]. Eine volle Spur lehnt sofort ab.
- **Ein `fdatasync` je Gruppe.** Segmente sind vorab genullt und werden nie wiederverwendet, weil alte Bytes sonst eine Löschung überleben würden.
- **Reihenfolge:** `fdatasync` → `confirmed_seq` → Zeigertabelle → `visible_seq` → Antwort (`INV-LOG-3`); schweres Index-Apply (`CommitApplier`) läuft entkoppelt über den `ComputePool`.
- **Ergebnis & Idempotenz (`INV-IDEM-2`, `D-NEU-7` + `B-10`-Abgleich):** `Committed`, `Rejected` (sicher nicht geschrieben) oder `DurabilityOutcomeUnknown`. Raten- und zeitunabhängige **`WriterIdempotencyTable`** je registriertem Writer (`(writer_id, writer_epoch, writer_seq)` + `last_batch_hash: [u8; 16]`, `64 B/Writer`, `MAX_WRITERS = 256 / 1.024 / 4.096` = `16 / 64 / 256 KiB` im Checkpoint TLV 6, 0 Zusatzbytes im `CFR9`-Header; ersetzt das globale `65.536`-Eintragsfenster). Ephemere Clients verfallen frühestens nach `≥ 24 h` Boot-Zeit per LRU. Nach `DurabilityOutcomeUnknown`: bei `Poisoned` zuerst `reload_cold()`, dann mit identischem `WriterToken` wiederholen; bei evictetem Token/Epochenwechsel ist ungeprüftes Retry verboten (stattdessen OCC-Ist-Zustandsabgleich über frischen `Snapshot`, `B-10`).
- **Nebenläufige Änderungen:** Dokument-OCC (`ExpectedVersion::{Any, Absent, Exactly(KeyVersion)}`, wobei **`KeyVersion(NonZeroU64)` direkt die mutierende `CommitSeq` ist** — strikt monoton über Tombstone-Elision hinweg, **ABA-frei**, `B-4`) und Konsolidierungs-OCC (`base_seq`). Tombstone-Dichte `≥ 20 %` (`TOMBSTONE_COMPACT_DENSITY_BPS = 2_000`) löst vorzeitigen Basis-Merge aus; `ScanCursor` prüft alle 64 Skips `stop()` und setzt ab `MAX_TOMBSTONE_SKIPS_BEFORE_HINT = 1_024` ein Merge-Hint-Flag. Kein 2PC, kein SSI, kein `TxBuffer`.
- **Schreibverstärkung & Messung (`D-208`):** Jedes `fdatasync` schreibt im Format-9-Log mindestens eine volle 4-KiB-Seite (`IO_ALIGN = 4_096 [F]`, wahrt `INV-LOG-1`). Deshalb ist Sammeln (`upsert_batch`, `B-751`) Pflicht; der aktive WAL-Schreibmodus (`pwrite + fdatasync` gepuffert + `POSIX_FADV_DONTNEED` nach Versiegelung vs. `O_DIRECT | pwritev2(RWF_DSYNC)` auf 4-KiB-Grenzen) sowie Vorabnullung vs. `fallocate` (`M1`-Kippbedingung) werden durch `EXP-1`/`EXP-2`/`M5` entschieden (`D-207`, `D-208`). WA wird ausschließlich über `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD bewertet (nicht über `/proc/self/io write_bytes` allein). Ziel bei Dokumentlast: ≤ 3,5× (`Edge`, `Standard`), ≤ 4× (`Micro`) [P].

### 5.5 Öffnen, Log-Ende und Fehlerzustand (Soll, `D-183`, `D-199`)

- **Öffnen & Erstanlage (`INV-PUB-3`, `INV-LOG-5`, `INV-LOCK-2`, `D-NEU-2/6`):** Jedes neue Zwischenverzeichnis inkl. `parent(data_dir)` wird vor erster Bestätigung per `sync_dir` gesichert (Ausnahme `EACCES`/`EROFS` auf schreibgeschütztem Root-Mount nur explizit im `OpenReport.parent_dir_synced = false`). Reihenfolge: `.dirlock` (`flock`, `O_CLOEXEC`, `(st_dev, st_ino)`-Register) → `FsClass`-Prüfung (lehnt `OverlayFs`, `VirtioFs`, `Tmpfs`, `Fuse`, `Network`, `FatExfat`, `btrfs`, `ZFS`, `ext4 data=journal` ab) → Superblock A/B (kein stiller Fallback auf älteren Slot bei validem neuerem Slot + defektem/fehlendem Checkpoint!) → Rollback-Anker (`sb.hw_rollback_counter >= anchor - 1`) & `last_host_fingerprint`-Klon-Check (`boot_epoch += 1`) → `subjects.kdb`-Altslot-Nachlauf (`epoch < epoch_kek_id` überschreiben + `fsync`) → Checkpoint → Log-Kette ab Nachspielpunkt mit **zwingender `X`-Neuberechnung je Record** (`INV-LOG-4`) → Waisen entfernen → `ReadGate` + Zähler laden → `fdatasync` letztes Log → `store.sb(clean=0)` → Threads starten.
- **Zweistufige Aktivierung & Log-Ende (`INV-LOG-2`, `INV-LOG-5`, `INV-DELETE-6`):** Kein Frame wird vor `fdatasync` des 4-KiB-`SegmentHeader` geschrieben. Ein non-zero-Kopf mit ungültigem `H` gilt **genau dann** als beweisbar unbestätigter Torn-Activation-Header (→ `unlink + sync_dir`, neue `seg_id + 1`), wenn es die höchste Datei ist, nicht im Checkpoint steht, `clean_state == 0` / `log_end_seg < seg_id` gilt und ab Offset `4.096` kein gültiger `CFR9`-Frame liegt; sonst `Err(LogCorruption)`. Unbestätigte Bytes hinter einem Log-Abriss an 4-KiB-Offset `o` werden beim Öffnen sofort per `ftruncate(o) + fsync` entfernt und das Segment unter `INV-DELETE-5` zur Löschung vorgemerkt. Mindestzusage des Mediums: ehrliches `FLUSH`/`FUA` + Powersafe Overwrite auf 4-KiB-Blöcken (`AWUPF`, nicht `AWUN`; eMMC 5.1 Reliable Write, `B-3`).
- **Nach einem Sync-Fehler (`fsyncgate`, `INV-RECOVER-3`, `D-NEU-5`):** kein zweiter Versuch. Der Store ist `Poisoned`, Schreiben ist gesperrt, Lesen bis `confirmed_seq` bleibt möglich. `reload_cold()` erfordert zwingend `direct_io_verified == true` (kein gepufferter Rückfall, kein `O_DIRECT|O_CREAT`) und bleibt sonst fail-closed `Poisoned` (`ColdReloadRequiresDirectIo`).
- **Herunterfahren (`prepare_shutdown(budget) -> ShutdownReport`):** Hintergrundarbeit abbrechen → Annahme schließen, P0 zuerst leeren → letzte Gruppe sichern → Checkpoint, wenn das Budget reicht → Superblock als sauber geschlossen markieren (`reserved_emergency_fd` sichert Shutdown bei `EMFILE`).

### 5.6 Umlagern, Flash-Schutz und voller Datenträger (Soll, `D-201`)

- **Umlagern statt Verdichten (Hot/Cold, `D-NEU-8/11`):** Ein Segment wird in `Kind 2` umgeschrieben, wenn mindestens die Hälfte seiner Bytes tot ist (`RELOCATE_DEAD_RATIO_BPS = 5_000` [P]; bei `< 15 %` Freiplatz adaptiv `RELOCATE_PRESSURE_DEAD_RATIO_BPS = 2_500` [P], `B-8`) oder sein Löschtermin (inkl. abgerissener Segmente nach `INV-DELETE-6`) erreicht ist. Lebende Wert-Chiffrate werden unverändert (ohne `Subject-DEK`) kopiert; FADE liest nur die `Store-DEK`-geschützte `key_box` für das `KeyRunShard`-Update und rechnet `M_rec` am Zielort neu. `X` bleibt dank des rein `store_id`-abhängigen Seeds unverändert. Bitrot in einem Quellsegment oder fehlender `Store-DEK` bricht FADE fail-closed ab (`LogCorruption` / `InvalidKey`).
- **Hintergrund-Scrubbing (`INV-SCRUB-1`, `D-NEU-11`):** `ctx-maint` prüft alle versiegelten Segmente zyklisch (`30 / 14 / 14 / 7 d`, gedrosselt auf `2 / 8 / 32 / 16 MiB/s`) per `O_DIRECT + RWF_DONTCACHE` (0 B Flash-Write-Wear). Defekte `Kind 3/4`-Dateien heilen aus dem Log; defekte `Kind 1/2`-Wahrheitssegmente werden persistent markiert (`scrub_corrupt_count += 1`) und fail-closed isoliert.
- **Löschfrist & `INV-ENOSPC-1` / Fehlerklassen (`B-8`, `D-NEU-10`):** Zurückgezogene und abgerissene Daten sind nach 24 h (`Regulated`) oder 7 Tagen (sonst) physisch entfernt (`INV-DELETE-5/6`). `RESERVE` (`20 / 72 / 264 MiB`) deckt im schrittweisen Ein-Segment-Löschlauf (nach `Kind 4`-Abwurf) `2 · MAX_FILE_BYTES + LOG_SEGMENT_BYTES + 2 · C_max` (`+15 %` × `1,33`) samt `free_inodes`-Prüfung. `ENOSPC`/`EDQUOT` geben `RESERVE` frei (`ReadOnlyDegraded`, Lesen & `erase` offen); `EROFS` (`ext4 errors=remount-ro`) setzt `DegradedCause::ReadOnlyFilesystem` und lehnt auch `erase` ab; `EMFILE`/`ENFILE`/`ENOMEM` vergiften nicht; `EINTR` retry ≤ 16; `ESTALE` vergiftet sofort. `OverlayFs`, `VirtioFs`, `Tmpfs`, `btrfs`, `ZFS`, `FAT`, Netzwerk-, `FUSE`-Dateisysteme und `ext4 data=journal` werden abgelehnt (`allow_cow_fs` nur in `Standard` ohne `INV-ENOSPC-1`/`INV-RECOVER-3`).
  **Ist am heutigen Kern (`D-227`):** Die Frist zählt ab der Wanduhrzeit des Retire-Commits aus der Uhr des Stores, auch über Neustarts. `PurgeSchedule` läuft ab der halben Frist; die CLI holt eine überschrittene Frist beim nächsten Aufruf nach. Ohne laufenden Prozess gibt es keine Zusage, akkumulierte Boot-Zeit (`INV-CLOCK-1`) wird nicht gespeichert. **Ist im Speicherkern (`B-593`):** Grabsteine und überschriebene Fassungen verschwinden durch Verdichtung nach 7 Tagen, mit `LsmConfig::profile = Regulated` nach 24 Stunden, auch bei ruhendem Store und über Neustarts; die Fristuhr läuft nie zurück, ihr Stand steht in `clock_hwm_unix_ms`. Ohne RTC zählt ausgeschaltete Zeit nicht, ein älterer Lese-Snapshot schiebt die Verdichtung auf, und die alte Generation nach `CompactCutover` erfasst die Frist nicht (`B-599`). CLI und MCP wählen noch kein Profil (`B-598`).
- **Migration (`INV-MIG-1`, `D-NEU-12`):** Ausschließlich Side-by-Side (`contextra migrate --from <alt> --to <neu>`) mit unveränderter Quelle und `MIGRATION_COMPLETE` + `fsync` + `sync_dir`.
- **Flash und Energie:** Zähler für physisch geschriebene Bytes, Alarmgrenzen und Tagesbudget je Profil (§2.5), I/O-Grenze für Hintergrundarbeit, Pause unter `battery_low = 15 %` [P].
- **Rückstau (`PressureMonitor`):** `Normal` → `Elevated` (100 wartende Commits: Reflexion pausieren, P3 verwerfen) → `Critical` (500: Suche auf BM25 reduzieren, nur P0 und P1 annehmen, Alarm).

### 5.7 Lesepfad und RAM-Budget (`D-196`, `D-201`)

1. **`O_DIRECT` + S3-FIFO und Laufzeit-Kernel-Feature-Detection (`KernelCapabilities::probe`, `D-196`, `D-211`):** Alle versiegelten Dateien werden 4-KiB-ausgerichtet (verifiziert via `STATX_DIOALIGN` ab Linux 6.1, sonst `4096-B`-Fallback; **nie** mit `O_DIRECT|O_CREAT`, `N-09`) über den 128-B-`CachePadded` S3-FIFO-Cache gelesen. Da NVIDIA JetPack 6.x (L4T 36.x) auf **Linux 5.15** und JetPack 7.x (L4T r39.x) auf **Linux 6.8** laufen, prüft `KernelCapabilities::probe(data_dir)` Syscall-Fähigkeiten zwingend zur Laufzeit ohne `uname`-Parsing: `RWF_DONTCACHE` (Linux ≥ 6.14) fällt auf `POSIX_FADV_DONTNEED` zurück, `RWF_ATOMIC`/`STATX_WRITE_ATOMIC` (Linux ≥ 6.11, oft `AWUPF = 0`) fällt auf Prüfsummen-gesicherte 4-KiB-Frames zurück, und `FALLOC_FL_WRITE_ZEROES` (Linux ≥ 6.17) fällt auf `fallocate(0)`/Prezero zurück. `ext4` mit `data=journal` (deaktiviert `O_DIRECT`, Kernel-Entfernung Jan 2028) wird fail-closed abgelehnt. Top-`3·k`-Rerank und wertlesende `ScanCursor`-Läufe nutzen QD4-Batch-Prefetch (`SstableReader::get_blocks_sync_with_qd`). Zeigt `EXP-3`/`M5` auf NVMe **und** eMMC `O_DIRECT` Kalt-p99 `> 1,3×` gepuffert, wechselt der Lesepfad formatneutral auf `BufferedNoCache` (`pread` + `POSIX_FADV_DONTNEED` bzw. `RWF_DONTCACHE`). Ein gepufferter Rückfall in Testumgebungen (`tmpfs`, `allow_buffered_fallback_for_tests`, in `Regulated` verboten) deaktiviert `reload_cold()` (`INV-RECOVER-3`).
2. **`mmap` gibt es nicht**, auch nicht als Schalter (`LsmConfig::use_mmap` wird in `Single-Truth-8R` `C4.2` vollständig entfernt). Kein `io_uring`.
3. **Lesen ohne Sperre (`INV-VIEW-2`) & Lease-Revocation (`H-08`):** Ein `Snapshot` hält `Arc<StoreView>` höchstens `SNAPSHOT_LEASE_SECS = 30 s` [P]. `get`, `cursor` (alle 64 Schritte und vor Block-I/O) und `log_scan` prüfen `pin_revoked` und Deadline → `SnapshotExpired`. Das Löschgate wird live geprüft (`INV-DELETE-2`); DSGVO-`Purged` wartet auf `FileLease::is_released() == true` (`INV-DELETE-6`).
4. **Vektoren:** Im RAM liegen nur SQ8-Codes, Parameter und Graphtopologie (**56,5 MiB real** bei 100.000 × 384 d: 38,1 MiB SQ8 + ~18,4 MiB HNSW-Topologie `m = 16`, passt in die `Edge`-Kappe von 72 MiB, `D-208`). `f32` wird für die Top-`3·k` aus dem Record gelesen; derselbe Lesevorgang liefert den Anzeigetext.
5. **Budget als Typ (`INV-MEM-1`, `INV-CAP-1`):** Große Puffer entstehen nur gegen eine Reservierung im `BudgetLedger`; alle wachsenden Strukturen tragen harte Profil-Kappen. Die Summe aller Teilbudgets bleibt ≤ 0,88 · `max_ram_mb`; ab 80 % schrumpft der Cache und die Reflexion pausiert.
6. **`contextra doctor`** prüft `/proc/mounts` (`barrier=1`, `data=ordered`, Warnung/Ablehnung bei `data=journal` oder `errors=continue`), `/sys/block/<dev>/queue/{fua,write_cache,logical_block_size,hw_sector_size,atomic_write_unit_min,atomic_write_unit_max}`, `statx(STATX_DIOALIGN)`, die echte `fsync`-Latenz (Warnung unter 20 µs) sowie optional `--scrub-thorough` (`N-13`).

### 5.8 Übergang: VoI-gegateter Stufenpfad (`D-211`, `D-207 §1.5`)

Die Umsetzung folgt dem nach Informationswert pro Entwicklertag (`VoI/d`) gestaffelten Fünf-Phasen-Pfad aus [`D-211`](entscheidungen/D-211-single-truth-8r-architekturentscheid.md) und [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md):

1. **Phase 0 (Messhygiene, VoI & CI-Fix, `WS-0`):** CI-Gates und `Cargo.lock` bereinigen, Harness auf `MemorySwapMax=0`, `n ≥ 5`, `POSIX_FADV_DONTNEED`, `/sys/block/*/stat` und cgroup v2 `io.stat` umstellen (`B-1071`, `B-1072`, `B-34`), echte `F-03`-Defekte beheben (`B-548`) und valide Baselines für `M4`, `M7`, `EXP-1` (inkl. SST-only-Sondierung), `EXP-2`, `EXP-3` sowie LazyFS-Erstlauf erheben.
2. **Phase 1 (Spur A — Indizes & SIMD, formatunabhängig, `WS-1`/`WS-2`):** `StoreRescoreReader` direkt auf `SSTable V5` + `FlatIndex::new_sq8_only` (`B-717`/`B-350`), segmentiertes ParlayANN-HNSW auf `ComputePool` L2 (`B-718`/`B-359`), Pre-Scope & ACORN-1 (`B-709`), `IndexCache` (`Kind 4`, `Z-9`) + `F-01`-Fix (`derived_rebuild_needed()`), Multi-Gen-`ViewSlot`, `-F`-Clippy (`B-950`) sowie AVX-512/NEON-SQ8-Parität (`B-250`, `B-252`, `EXP-4`).
3. **Phase 2 (EU-Compliance & Krypto, formatunabhängig, `WS-3`):** `mlock`-Vault (`B-202`), `keys/subjects.kdb` (`B-300`), Ed25519-`DeletionProofV4` (`B-301`, `B-851`, `B-1002`), Argon2id `p = 4` + `CMT-4` (`B-302`, `B-303`, `B-500`), alle 5 `B-55c`-Fixes.
4. **Phase 3 (`Single-Truth-8R` Store-Reduktion & `0 tokio`, `WS-4`/`WS-5`):** `MANIFEST` v3 + `DurableFileWitness`, SST-KV-Katalog, Lethe/FADE-Compaction, Löschung von `CSG2`/`ACT7`/`use_mmap`, `KernelCapabilities`, `RESERVE 20/72/264 MiB`, `CommitActor`/`CommitTicket` (`0 unsafe`), `RankedMutex`, synchrone Ports (`B-152`) und Streichung von `tokio`/`futures`/`ahash`/`rand` aus Ring 0/1 (`TRANSITION E29` vor `2027-04-30` schließen).
5. **Phase 4 (Verifikation, Gates & revidierte Abnahme `B-539`, `WS-6`/`WS-7`/`WS-8`):** Sequenzielles `AB-2` (cgroup `MemoryMax=6G`, Miri `< 180 s`), `AB-3` (LazyFS `≥ 300` Zyklen + `dm-log-writes` + `dm-flakey`), `AB-4` (10×100k Soak), `AB-5`/`AB-6` (inkl. volles Loopback-`ext4`), `syn`-AST-Gate (`B-952`), `0` Test-`unsafe`, Edge-Security, SBOM, 1.1-Anker.

**Dreistufige Entscheidungs- und Eskalationsregel (`D-207 §1.5`, `D-211`):**
- **Freigabe `Single-Truth-8R` für 1.0:** `AB-1`–`AB-4` bestanden (max. ein einmalig behobener struktureller Defekt am eingefrorenen 8R-Prüfling), `AB-5` (`Block-WA < 6,0×` bei `grp = 1`) und `AB-6` (`0` Restbytes, 100 Erases @30k `≤ 5 s`) bestanden.
- **Inkrementelles `Blob-V6` (`docs/SPEC-IMPL-8R.md §11.2`):** `AB-1`–`AB-4` und `AB-6` bestanden, jedoch `AB-5` verfehlt (`≥ 6,0×`) → Value-Separation ab `1.024 B` ohne Neubau (Stop-Loss `≤ 9 PW`).
- **Bedingter Fallback `O2` (`Format 9S` / `kern9`):** Ein zweiter struktureller Defekt in `AB-1`–`AB-4` am eingefrorenen 8R-Prüfling **oder** gemeinsames Scheitern von `AB-5` **und** `AB-6` **oder** Phase-3-Aufwand `> 10 PW`. Vor Eintritt einer dieser Bedingungen entsteht kein Format-9S-Code. Ein Release enthält nie beide Kerne.

### 5.9 Kanonische Verträge des Zielkerns (`D-209`, verbindlich für alle Crates)

Diese vier Verträge sind die **einzige** Quelle für Fragen zu Lesepfad, Commit-Annahme, Prüfsummen und Profilkennung. Backlog-Einträge, Entscheidungen und Entwürfe verweisen auf sie, statt sie zu wiederholen. Wer abweicht, ändert zuerst diesen Abschnitt (`D-181`).

1. **Sichtvollständigkeit und Sichtkosten (`INV-VIEW-2`).** Die publizierte Sicht trägt Sichtbarkeits-`CommitSeq`, Generationen, Zeigertabelle, Schlüsselläufe und Datei-Handles. Ein Leser berührt nach dem atomaren Laden keinen weiteren gemeinsam veränderlichen Zustand — deshalb braucht der Lesepfad **kein** Lock und **keinen** Retry. Die Zeigertabelle ist strukturteilend (Pfadkopie, Verzweigungsgrad 32): Eine Publikation kostet `O(k · log32 n)`, niemals `O(n)`. Ein Voll-Clone je Commit wäre der Bruch dieses Vertrags, ein geteilter veränderlicher Zustand ebenso.
2. **Löschen wirkt sofort (`INV-DELETE-2`).** Das Löschgate liegt **nicht** in der unveränderlichen Sicht, sondern wird bei jedem Zugriff live geprüft (eine `Relaxed`-Atomic-Last im Schnellpfad). Ein in die Sicht eingefrorenes Gate würde bis zu `SNAPSHOT_LEASE_SECS` gelöschte Daten weiter ausliefern. Die in der Sicht mitgeführte Gate-Epoche ist ausschließlich Hinweis für die Cache-Invalidierung.
3. **Commit-Annahme ist nicht-blockierend.** Sowohl die Store-API als auch der Port nehmen Commits an, ohne auf Dauerhaftigkeit zu warten, und geben ein Ticket zurück (`CommitTicket` bzw. portseitig `CommitHandle`), das erst durch Warten oder `Future`-Abschluss zur Dauerhaftigkeitszusage wird. Eine blockierende Bequemlichkeitsform ist zulässig, aber auf Verwaltungs- und CLI-Pfade beschränkt; Index-Schichten in Ring 3 dürfen sie auf dem `ComputePool` nicht aufrufen (`INV-ASYNC-1`, Gate in `tests/arch`).
4. **Prüfsummen belasten den Commit-Thread nicht, Recovery prüft vollständig (`INV-LOG-4`, Zusage-Korrektur `D-NEU-1`/`D-NEU-3`).** `XXH3-64` (`X`) je Record nutzt einen **rein `store_id`-abhängigen** Seed (`BLAKE3("CTX-X-SEED-V9" ‖ store_id)[0..8]`) mit genulltem `commit_seq`, `X` und `M_rec` im Input; so berechnet der **Aufrufer-Thread** `X` vorab, und FADE überträgt `X` bitgleich. Die Frame-Kette `K` bindet den Frame-Kopf, die Adresse `(seg_id, off)` und `(rec_seq_i ‖ X_i)` aller Records, nicht deren Rumpfbytes (`O(64 + 16·r)` auf `ctx-commit`). Beim Öffnen berechnet Recovery `X` verpflichtend über alle Rumpfbytes jedes Records neu (`F-10`). In Art-2-Segmenten bindet `M_rec` die Zieladresse sowohl verschlüsselt (`Store-DEK`) als auch unverschlüsselt (`"CTX-MREC-PLAIN-V9"`).

**Dateinamen (`D-207` Abschnitt 3.6, bestätigt).** Zwei Präfixe: `log-<id>.cseg` trägt Wertlog und Umlagerung (Arten 1/2), `idx-<id>.cseg` Schlüsselläufe und Index-Caches (Arten 3/4). Nur so trennt ein Verzeichnis-Listing beim Öffnen Wahrheit von ableitbarem Cache, **ohne jede Datei zu öffnen** — Voraussetzung für Clean-Open `≤ 15 ms`. Die `kind`-Angabe im Segmentkopf bleibt die verbindliche Prüfung; ein Widerspruch zwischen Präfix und `kind` ist fail-closed.

**Profilkennung.** Der persistierte Zahlwert des Profils (`1 = Micro`, `2 = Edge`, `3 = Standard`, `4 = Regulated`) wird ausschließlich über eine ausdrückliche Abbildung geschrieben und gelesen, nie über `as u32`: Die Variantenreihenfolge von `DeploymentProfile` beginnt heute mit `Standard`, und das Einfügen von `Micro` verschiebt jede implizite Diskriminante.

---

## 6. Hybrid-Retrieval, Pre-Scope, Kalibrierung und Ingest (`D-195`, `D-202`)

Jedes Signal ist einzeln abschaltbar; **BM25-only** ist ein vollwertiger, durch `--no-default-features` verifizierter Betriebsmodus.

### 6.1 Normative Hybrid-Suchpipeline (`INV-SEARCH-1..3`, `D-202`)

1. `k ← min(k, MAX_SEARCH_K)` (`MAX_SEARCH_K = 1.000` [F]).
2. **Snapshot-Pin (`INV-SEARCH-1`, `D-208`, `D-211`):** Ein einheitlicher `CommitSeq` für alle Signale über `acquire_consistent_snapshot()` (Multi-Generationen-`ViewSlotCell`, `MAX_PINNED_GENERATIONS = 8`, 0 Locks im Lese-Fastpath, für `build_scope()`, `explain()`, `get()` und `cascade_plan()`); Budget-/Deadline-Prüfung startet sofort (Ablauf in Vorphase ⇒ `seq = CommitSeq(0)`, `hits = []`, `deadline_hit = true`, `DegradedSignal::Scope`).
3. **Pre-Scope (`INV-SEARCH-3`, vor jeder Signalausführung):** Einmalige Berechnung der gültigen Slot-Menge als `RoaringBitmap`:
   $$\text{allowed} = \text{VisTable}(\text{seq}) \setminus \text{ErasureGate} \setminus \text{Superseded} \cap \text{MetadataIndex}(\Phi) \cap \text{TimeWindow} \cap \text{ValidityWindow} \cap \text{MemoryType} \cap \text{TrustMin} \cap \text{Scope}$$
   Mandanten-, Scope-, Taint- und Löschprüfungen entfallen niemals aus Zeitgründen.
4. **Parallele Signale auf `ComputePool` (mit kooperativem `DeadlineGuard`, Stride 64):**
   - **Vektorsignal (bei Query-Vektor ≠ 0):**
     - **SIMD & Cross-ISA (`D-208`):** ARM64-NEON (`sdot`/`udot` ARMv8.2+, `vmull_u8` ARMv8.0) und AVX2/VNNI 4-Vektor-Batch-Kerne (`u8 × i8`), L2-Normalisierung beim Insert (Cosine ohne `sqrt()`), branchlose SIMD-Finite-Prüfung (`0x7F80_0000`). Bit-exakte `i32`-Akkumulation im SQ8-Bulk-Scan + FMA-freie `f64`-Reduktion im Top-`3·k`-Rescoring sichern bit-identische Rankings über x86_64 und ARM64.
     - **Exakter SQ8-Crossover:** Für `|allowed| ≤ EXACT_SQ8_SCAN_THRESHOLD` (`5.000` Slots [P]) exakter SQ8-SIMD-Scan über `allowed` + `f32`-Nachbewertung der Top-`3·k` aus dem Log-Record (kein Verlust durch Graph-Fragmentierung). In L1 auf eMMC entfällt die Nachbewertung [P].
     - **Darüber (segmentiertes HNSW, `D-208`):** Unveränderliche Base-/Delta-Segmente (Tiered 4k–32k) + kleiner Flat-Tail (`≤ 4.096`) statt Voll-Rebuild; deterministischer, Lock-freier Batch-Parallel-Build (ParlayANN-Muster), Software-Prefetch, `Patience`-Early-Stop, verpflichtendes `calibrate_ef()` (`RECALL_EF_FLOOR = 128` [P]). Alle Profile mit HNSW (`Edge`, `Standard`, `Regulated`) nutzen **ACORN-1** (HNSW `m = 16`, 2-Hop-Expansion zur Suchzeit, 0 RAM-Aufschlag). Kein ACORN-γ: die Build-Time-Kantenerweiterung kostet laut `docs/SPEC-IMPL-DR2.md` §3.1 ein Vielfaches an Bauzeit und RAM. Kein Query-Time-`gamma` in `ScopeConstraint`.
     - Vektor-Löschung mit Nachbarschaftsreparatur (`INV-VEC-DEL-1`), zweiphasiger Rebuild ab 10 % Tombstones [P], `NaN`/`±∞`/Nullvektor-Ablehnung.
   - **Textsignal (`contextra-text`):** BM25 (`k1 = 1,2`, `b = 0,75` [F]; auf `de_mini` sind `k1` 1,2 und 1,5 gleich gut, `B-411`) + `search_stoppable`, erschöpfend über `allowed` (Tie-Break `ChunkSlot`). **Ohne Block-Max-WAND und BM25F:** `df` und `avgdl` gelten nur über `allowed` (`I-ENG-8`), dafür wird jede Posting-Liste der Anfrage ohnehin ganz gelesen; WAND sparte nur Bewertungsschritte und war nie im Produktpfad. BM25F hätte keinen Nutzer, ein Chunk hat ein Textfeld (`B-405`). Deutscher Analyzer (`ß→ss`, Umlautfaltung, Komposita-Zerlegung, Kennungs-Tokenizer für Seriennummern/Frame-Namen); Fachwortschätze (`legal`/`medical`) hinter Feature `domain-vocabs` (`D-195`).
   - **Relations-/Graph-Signal (Release 1.1, §7.1):** Anker aus Anfrage oder Top-Text-/Vektortreffern; bei fehlenden Ankern `DegradedSignal` (`graph:no_anchor`), nie still.
5. **Fusion (auf `3·k` Kandidaten, Kürzung auf `k` erst danach):** Weighted RRF (`RRF_K = 60` [F]) sowie `FusionMode::Convex` (normalisierte Rohscores, `D-208`). **Ist im Code:** Vektor `1,0`, Text `0,65`, drittes Signal `0,35`. Zielkandidat Text `0,65` / Vektor `0,35` [P]; umgestellt wird erst nach Recall-Messung (`D-206`, `B-102`). Jeder Treffer trägt `SignalContribution{raw_score, rank, rrf_contribution}`. Ab Release 1.1 optional `DiBuD` (G3-Gate: ≥ 99 % Top-10-Gleichheit bei ≥ 30 % weniger Zugriffen).
6. **Optionaler Reranker (Release 1.1, Default aus, nie in `Micro`):** Anytime-Cross-Encoder mit Deadline.
7. **Rohfeature-Kalibrierung & Abstention (Release 1.1, `D-202`):** Operiert zwingend auf vornormalisierten **Rohsignal-Features** (`top1_cosine_sim`, `top1_bm25_len_norm`, `margin_top1_top2`, `multi_signal_overlap`, optional `rerank_logit`) — **niemals** auf RRF-Rangscores. Release 1.1: statische Split-Conformal-/Platt-/PAVA-Kalibrierung (`τ_abstain = 0,35` [P]; Gate: `ECE ≤ 0,05`, `AUROC ≥ 0,80`, Falschablehnung ≤ 5 %). Online-ACI folgt erst in Release 1.2 auf ausgereiften Feedback-Kohorten.
8. **Packer (`recall`) & Prompt-Injection-Rahmung (`D-177`):** `chars_per_token = 2,5` [F], präfixstabile Anordnung (Regeln zuerst), inhaltsgebundene Marke `hex16(BLAKE3-keyed(install_key, Blocktext))`. Treffer sind stets untrusted Daten.

### 6.2 Ingest und Lokale Inferenz (`D-156`, `D-195`)

- **Chunker (`contextra-ingest`):** Einzige Zerlegungslogik (Ziel 150–250 Wörter [P]; Codeblöcke/Tabellen bis 2.000 Zeichen ungetrennt, darüber nur an Zeilengrenzen geteilt, eine überlange Zeile auch dazwischen). Office-/E-Mail-Extraktoren (DOCX, PDF, RTF, LaTeX, E-Mail) liegen hinter Feature `ingest-office` (im B2B-CLI an, in Robotik-Builds abwählbar). Für Roboterbeobachtungen ist die Beobachtung selbst der Chunk.
- **Lokale Inferenz & Embedding-Lizenz-Policy (`contextra-infer-http`, `D-208`):** Ausschließlich `localhost` oder Unix-Socket (`INV-EGRESS-1`), Timeouts `5 s` Connect / `30 s` Request / max. 3 Retries [F]. Modellfingerabdruck wird atomar zusammen mit `CreateCollection` in einem Frame gebunden (`ModelMismatch` bei Abweichung); Modellwechsel atomar über neue `GenerationId`. **Lizenz-Policy für B2B:** Nicht-kommerzielle Modelle (CC-BY-NC wie `jina-embeddings-v3`/`v5`) sind in Produkt-Presets ausgeschlossen; Referenzmodelle sind MIT/Apache-2.0 (`multilingual-e5-small`/`nomic-embed-text-v2` auf R0, `Qwen3-Embedding-0.6B`/`BGE-M3` auf R2/R1). Voll-PLAID im Edge-RAM ist verworfen.

---

## 7. Weltmodell (Relationen & Graph) und Deterministische Kognition (zurückgestellt, `D-224`)

> Entwurf ohne Zusage und ohne Termin. Was davon schon im Code steht, bleibt. Die Löschpflichten für Ableitungen (§9.2) gelten für vorhandenen Code unverändert.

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
  - **Art.-17-Ableitungskaskade (EDPB Opinion 28/2024):** Bei `erase` einer Quelle greift als sicherer **Default** die sofortige Sperrung (`Gated`) und **physische Löschung aller transitiven Ableitungen** (konsistent mit `_ctx.relations`). Eine deterministische Neuberechnung von Stufe-1-Zentroiden aus verbleibenden Quellen läuft ausschließlich als optionaler, nachgelagerter Hintergrund-Job *nach* abgeschlossener Löschung. Behält der Aufrufer Ableitungen ausdrücklich (`Keep`), tritt dort bei `Purged` an die Stelle des Quellschlüssels die Quelle der Quelle, und die alten Fassungen werden mitgelöscht (`D-219`).
  - **Stufe 2 (generativ, Release 1.2, nur `Standard`/`Regulated`):** Pflicht-Grounding-Prüfung (`GroundingValidator`); bei Fehlschlag bleibt Stufe 1.
- **Arbeitskontext & Checkpoints (1.1):** `ClmScratchpad` (gepinnter Basiskontext + flüchtiges RAM-Scratchpad mit `ZeroizeOnDrop` + Auditkette `INV-CLM-1`), unterbrechbare Missionsschleife mit `dlq:`-Dead-Letter-Queue und RAII-Budget-Reservierung. `contextra-checkpoint` wird erst nach Implementierung der Tombstone-Restore-Sperre (`E-9`) und `WitnessLayer::Checkpoints` freigegeben.

---

## 8. Laufzeit, C-ABI, ROS-2 und Schatten-Adaptivität (zurückgestellt, `D-224`)

> Entwurf ohne Zusage und ohne Termin (`D-186` bis `D-190`, `D-198`, `D-204`). Vorhandener Code bleibt.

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
- **Zeitmodell (`D-202`, `D-207`):** Der Superblock hält `(boot_epoch: u64, last_kernel_boot_uuid: [u8; 16])` (monotoner Epochenzähler über Neustarts). Die Wanduhr ordnet und klemmt nie; ihr Vertrauensgrad steht als `WallTrust` (`Untrusted`, `Rtc`, `Synced`). `Observation` speichert unter reserviertem Präfix `_ctx.`: `{boot_epoch, mono_ns, wall_ns: Option<i64>}` auf Basis von `CLOCK_BOOTTIME` (überlebt Suspend/Standby). `TimeIndex` im RAM (24 B/Beobachtung) mit Pflicht-Hook `TimeIndex::remap(&moved)` in `rekey_view`.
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
- **Argon2id (RFC 9106 / OWASP):** 16-B-CSPRNG-Salt, 32-B-KEK; `Micro`: `m = 19.456 KiB (19 MiB), t = 3, p = 1`; `Edge / Standard / Regulated`: `m = 65.536 KiB (64 MiB), t = 3, p = 4`. **Ist:** `KdfParams::DEFAULT` nutzt `p = 4`; `KdfParams::MICRO` nutzt `p = 1` (`B-302`).
- **AES-256-GCM-SIV:** 96-Bit-CSPRNG-Nonces, **Soll:** verschlüsselt wird je Record; AAD sind der Record-Kopf (`0..80` mit genullter `CommitSeq`) und die `store_id` (`D-207` Abschnitt 3.6.4), für Index-Blöcke `store_id ‖ segment_id ‖ Blocknummer`. Ein **32-Byte-Key-Commitment (CMT-4, BLAKE3)** über `Nonce ‖ AAD ‖ Tag` bindet jedes Chiffrat an genau einen Schlüssel. Konservative Rotation bei `AEAD_MAX_MESSAGES_PER_SUBKEY = 2^30` oder `2^36` Blöcken (1 TiB). Die Rotation des Epochen-Schlüssels erfolgt dreistufig: neuen Platz unter `KEK_{e+1}` schreiben + `fsync` → atomarer TPM-NV/KMS-Switch → erst danach alten Platz überschreiben.
- **`KeyProvider` (`D-191`):** `PassphraseProvider`, `CredentialFileProvider` (fd-geprüft gegen TOCTOU, `mode & 0o077 == 0`, nicht im `data_dir`, `SameDevicePolicy`), `CallbackKeyProvider`, `Tpm2` via TPM2 Signed PCR Policies (`systemd-pcrlock` / `systemd-creds --tpm2-public-key`) + Offline-Recovery-Slot gegen OTA-Lockout.
- **Log-Kette:** Jeder Frame trägt einen BLAKE3-128-Wert `K` über den Vorgänger, `store_id`, `segment_id`, Offset, Frame-Kopf und `(rec_seq_i ‖ X_i)` (`D-209`, `D-NEU-1`, `INV-LOG-4`), bei Verschlüsselung mit Store-DEK als keyed BLAKE3. Sie gilt in allen Profilen und ersetzt das früher geplante `prev_tag`-Chaining.
- **`mlock`-Vault (`D-208`):** Wiederherstellung in `contextra-sys` (`4e4d6e915`) mit selektivem Pinning ausschließlich für Schlüsselmaterial und Krypto-Scratchpads (`≤ 512 KiB`, passt sicher in `RLIMIT_MEMLOCK = 8 MiB`); niemals `mlockall` auf den gesamten Prozess.
- **Verschlüsselter Export/Import (RFC 9180 HPKE):** Envelope Encryption (`DHKEM(X25519, HKDF-SHA256)`, `HKDF-SHA256`, `AES-256-GCM`, optional Argon2id-Passphrase-Wrapping), Ed25519-signiertes Manifest; der Store-DEK verlässt das System nie. Importierte Daten starten stets mit `source_kind = Import`, `trust = Perceived` (`INV-ROB-4`).

### 9.2 Verifizierbares Löschen, Normenkonvergenz und Garantiegrenze (`D-101`, `D-197`, `D-203`)

1. **Stufen:** `Retired` (`delete`, logisch ab `CommitSeq`) → `Gated` (`erase`, sofort unsichtbar über alle Layer inkl. abgeleiteter Zusammenfassungen) → `Purged` (physische Entfernung aus allen aktiven Dateien im `data_dir` + Subject-DEK-Widerruf) bzw. **`Restricted`** (Sperrung bei gesetzlicher Aufbewahrungspflicht nach Art. 17 Abs. 3 lit. b DSGVO / DIN EN ISO/IEC 27555:2025-09).
2. **Nebenläufigkeit (`D-197`):** **Ist:** Eine Sperre je Dokument verhindert, dass ein paralleler `upsert` beim Löschen verloren geht (`2685016d9`); alle älteren Generationen werden gefunden (`6d0283b73`); der 100-Runden-Test `upsert_erase_100_rounds` ist umgesetzt (`3d5bcd4d0`, **Verifiziert**; RSS-Spitze bei 100.000 Chunks offen in `B-712`).
3. **Löschlauf (`Single-Truth-8R` `D-211` / Fallback `9S` `D-207 §3.7.5`, `INV-DELETE-6`, `B-2`, `Z-9`):** Löschsatz und Live-Sperre (`Gated`) → `O(1)` Subject-DEK-Widerruf in `keys/subjects.kdb` (`CryptoErased`, 3-Phasen-Epochen-Rotation) → gezielte **Lethe/FADE-SST-Compaction** auf `subject_bloom`-getroffenen SSTables (`≤ MAX_FILE_BYTES`, im 9S-Fallback Segment-Umlagerung + 2 Checkpoints) und Bereinigung/Abwurf betroffener `Kind 4`-`IndexCache`-Dateien → atomarer `MANIFEST` v3-Rollover (`DurableFileWitness`) → Namenszahl jeder zu entfernenden Datei lesen (bei `st_nlink > 1` wird sie entfernt und die Ausnahme `ExternalHardlink { files }` eingetragen, `D-222` Nr. 6), jede Datei im `data_dir` gegen die Positivliste und das Manifest prüfen (unbekannt oder unreferenziert verhindert das Siegel, `D-222`), `FileLease::is_released() == true` abwarten, Altdateien per `unlink` entfernen und `sync_dir(data_dir)` fehlerfrei abschließen → zweistufiges `verify-erased` → `EraseComplete` committen → erst danach `DeletionProofV4` signieren und `Purged` melden. Bei `unlink`-/`sync_dir`-Fehlschlag entsteht kein Nachweis (`EraseStage::ErasePending`); nach Absturz setzt `open()` den Lauf (inkl. `subjects.kdb`-Altslot-Nachlauf) idempotent fort. Datendateien werden nicht überschrieben, weil das auf Flash keine Wirkung zusichert. Optionaler `MonotonicRollbackAnchor` (TPM2-NV / eMMC-RPMB) schützt `erased_through` gegen Block-Image-Rollback (`INV-ROLLBACK-1`).
4. **Zweistufiges `verify-erased` (`D-203`):** (1) Strukturelle entschlüsselte Verifikation über alle aktiven Layer (`Single-Truth-8R`: `MFW5`-WAL, `MemTable`, `SSTable V5`, `MANIFEST` v3, `IndexCache`, `Relations/Graph`, Schlüsselregister; 9S-Fallback: Log, Schlüsselindex, Index-Cache, Checkpoint) inkl. Positiv-Kontroll-Selbsttest + (2) Rohbyte-/Canary-Pass auf aktiven Dateien in `data_dir` (Exit `0` bei 0 Treffern, Exit `7` bei Fund). **Ist (`D-226`):** Stufe 1 ist das Siegel des Löschkerns, Stufe 2 eine Stichprobe nach Inhaltsmarken im Klartext. `Purged` nennt seine Grundlage: `content_scan` (beide Stufen) oder `seal` (nur Stufe 1: verschlüsselter Store, wo Stufe 2 nichts aussagen kann, oder der löschende Prozess endete vor seinem Scan). Ein Fund in Stufe 2 verhindert `Purged`; konnte sie im Klartextspeicher nichts prüfen, bleibt es bei `unscanned`. **Grenze der Stufe 2 (`B-760`):** Ein Lauf ohne Fund heißt `sample_clean`. Geprüft werden Fenster zu höchstens 64 Byte aus Anfang, Mitte und Ende jedes gelöschten Textes und Vektors sowie Namen, nicht der gesamte Inhalt. Ein Rest außerhalb der Fenster (kurzer Ausschnitt, einzelner Term, andere Kodierung) fällt nicht auf. Eine Vollabdeckung ist mit begrenztem RAM nicht vorgesehen: Die Dateien werden zwar blockweise gelesen, die Suchmuster wachsen aber mit der gelöschten Menge (bei `purge` unbegrenzt), liegen nach dem Entfernen nur noch im RAM und dürfen nie persistiert werden. Nach einem Abbruch sammelt die Wiederaufnahme die Marken aus den noch vorhandenen Datensätzen (höchstens 1024 Dokumente je Lauf, `B-762`). `verify-erased <Quelle>` belegt aus dem Löschbeleg (Exit `0` belegt gelöscht, `3` Quelle unbekannt, `7` vorhanden oder offen); `verify-erased --bytes <Folge>` sucht nur Bytes und belegt keine Löschung (Exit `0` kein Treffer, `7` Treffer oder wegen Verschlüsselung nicht prüfbar). Die freie Bibliotheksfunktion dafür ist `scan_bytes`.
5. **Ed25519-`DeletionProof` v4:** Erstellung erst nach `Purged`/`Restricted` (`INV-DELETE-1`) **und** vollständig geleerter persistenter Graph-Löschqueue für dieses Subjekt (`pending_graph_ops(subject) == 0`; vorher bleibt Status `EraseStage::Purging`). Bindung an `LayerWitness`-Digests, kanonisches TLV mit ausdrücklicher Signaturalgorithmus-Kennung (unbekannte Kennung wird abgelehnt, `D-216`), kein Klartext, in `Regulated` hardwaregebundener Signaturschlüssel (TPM2/SE), extern prüfbar via `contextra verify-proof`. Das Feld `hardware_root_backed` sagt, ob auch Flash-Reste des alten Schlüsselmediums wertlos sind.
6. **EU-Normenkonvergenz & asymmetrischer Offline-Konservatismus (DSGVO + EU AI Act Art. 12/19/26 + EU-MaschinenVO 2023/1230):**
   - Kalendarische **`RetentionClass`**: `StandardPii(max_ttl_days = 30)`, `StatutoryLog(min_retention_days: 180 / 365 / 1825)`, `LegalHold(reason_id)`.
   - **Asymmetrischer Offline-Konservatismus:** Für **Mindestfristen** (`StatutoryLog`) zählt offline nur akkumulierte `CLOCK_BOOTTIME` (konservativ: nie zu früh löschen). Für **Höchstfristen** (`StandardPii`) zählt ausgeschaltete Lagerzeit mit — daher ist für `Regulated` eine batteriegepufferte RTC oder signierter NTS-Sync Pflicht (`contextra doctor`-Gate); bei unbestätigter Wanduhr erfolgt nach Synchronisation sofortiger rückwirkender Abbau (über `boot_epoch → wall_offset`) plus `OFFLINE_PII_GRACE`: In `Regulated` 0 Tage, dort werden betroffene Daten ohne bestätigte Uhr sofort **gesperrt** statt gezeigt; sonst 7 Tage Boot-Zeit. Automatisch gelöscht wird nur bei `WallTrust ≥ Rtc`, und wenn Wanduhr und Boot-Zeit um höchstens 1 h auseinanderlaufen [P].
   - **PII-freies Compliance-Audit-Log:** HMAC-verkettet + Ed25519-Kettenkopf; enthält ausschließlich opake Ereignis-IDs, Software-/Modell-Fingerabdrücke, Policy-Entscheidungen, Konfidenzwerte und gesalzene Hash-Commitments, sodass Art.-17-Löschungen die 6-Monats- bzw. 5-Jahres-Auditkette nie brechen.
   - `LegalHold` führt zu `EraseStage::Restricted` (mit `Hold-DEK`-Umschlüsselung) und protokolliert `ErasureException::LegalHold` im `DeletionProof`.
7. **Garantiegrenze (verbindlich für alle Produkttexte, `D-101`, `D-193`, `D-211`, `B-5`):** Die Byte-Verifikation gilt ausschließlich für aktive Dateien im `data_dir`. **Nicht erfasst** sind Dateisystem-Journals (`ext4 jbd2`), Copy-on-Write-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-/eMMC-Wear-Leveling/FTL-Reserveblöcke, OS-Swap, Core-Dumps, Prozessspeicher bis zur Freigabe, externe Backups/Checkpoints und Caches externer Inferenzdienste. Diese Ebenen werden durch das zweistufige Modell adressiert: Subject-DEK-`CryptoShred` gemäß **NIST SP 800-88 Rev. 2** (26.09.2025, *Cryptographic Erase* als anerkanntes *Purge*-Verfahren bei ≥ 128 Bit Schlüsselstärke) und **BSI IT-Grundschutz CON.6** **kombiniert mit** physischer FADE-Bereinigung aktiver Dateien. Eigene Schlussfolgerung, keine Vorgabe und keine Bestätigung für eingebettete Speicher: Die **EDPB Guidelines 02/2025 Version 2.0** (07.07.2026) behandeln die Verarbeitung über Blockchains; daraus übertragen wir, dass verschlüsselte personenbezogene Daten personenbezogen bleiben und Schlüsselvernichtung allein die physische Bereinigung aktiver Dateien nicht ersetzt und **DIN EN ISO/IEC 27555:2025-09** — **unter der expliziten Betriebsvoraussetzung**, dass `keys/subjects.kdb` (und `Kind 4`-Caches) nicht gemeinsam mit dem Daten-Backup archiviert werden. `erase --stage purged` ändert exportierte Offline-Backups nicht rückwirkend; bei Totalverlust des `data_dir` schützt das extern signierte **`ErasureLedger`** per Pre-Open-Löschreplay in `Health::RestoreSanitizing` (`INV-BACKUP-1`).

**Ist zu Nr. 1 bis Nr. 7 (Statisch geprüft am Stand `31e5a2a2a`); die Punkte oben sind sonst Vertrag, keine Zusage über den Code:**

- Kein Löschweg widerruft einen Schlüssel (`B-308`, `B-573`); die Stufe `CryptoErased` lehnt ab. `Purged` beruht auf physischer Entfernung, Grundlage nach Nr. 4 (`D-226`). Die Registratur für Schlüssel je Dokument ist im Bau (`D-229`).
- `DeletionProof` v4 ist als Format in `contextra-crypto` vorhanden, aber an keinen Löschweg angeschlossen; `contextra verify-proof` gibt es nicht.
- Kein Löschweg erzeugt `Restricted`, `LegalHold` sperrt und schlüsselt nichts um.
- Das `ErasureLedger` und der Löschreplay beim Öffnen gibt es nicht: **Eine zurückgespielte Sicherung macht spätere Löschungen rückgängig** (Betrieb: [`BETRIEB-LOESCHUNG.md`](BETRIEB-LOESCHUNG.md)).
- `drop_collection` ist nicht unterstützt.

### 9.2.1 Oberste Priorität: saubere Löschkette ohne Reste (`D-224`)

Arbeit an diesen Kriterien geht jeder anderen P0- und P1-Arbeit vor. „Rest“ heißt Text, Metadaten, URI, Dokumentschlüssel, Terme oder Vektorbytes einer gelöschten Quelle, auch als ungeschlüsselter Hash, in einer aktiven Datei im `data_dir`. Die Grenze aus §9.2 Nr. 7 gilt; darüber hinaus wird nichts zugesagt.

**Die Tabelle ist Soll.** Kein Kriterium ist vollständig nachgewiesen. **Ist (Stand `31e5a2a2a`):** `Purged` gelingt auch im verschlüsselten Store, dort mit `basis=seal`; `CryptoShred`, `DeletionProof` v4, `LegalHold` und `drop_collection` fehlen (siehe §9.2); die E2E-Abnahme ist noch nicht vollständig grün (`B-1004`). Offene Punkte und Reihenfolge: Wurzel-`BACKLOG.md`, Abschnitte „Aufträge des Besitzers“ und „Löschkette“.

| # | Kriterium (prüfbar) |
| --- | --- |
| `L-1` | Jede Löschprüfung läuft verschlüsselt **und** unverschlüsselt. |
| `L-2` | Sie gilt im selben Prozess, nach Neustart und nach `SIGKILL` an jeder Schreib- und Entfernungsstelle: entweder `Purged` ohne Rest oder ein sichtbar offener Auftrag, der fortgesetzt wird. |
| `L-3` | Erfasst sind alle aktiven Dateien: WAL, Tabellen, `MANIFEST`, Katalog, Text- und Vektordaten, `IndexCache`, Altfassungen, Ableitungen sowie Temp-, Quarantäne-, Verlust- und `orphan`-Verzeichnisse. Die Bytesuche hat je Schicht eine Positivkontrolle. |
| `L-4` | Die Löschfrist (`INV-DELETE-5`) gilt auch für zurückgezogene Daten und Altfassungen, über Neustarts und bei ruhendem Store (Test mit simulierter Uhr). |
| `L-5` | Nie Erfolg ohne Nachweis: Fassade, CLI und MCP melden `Purged` nur nach dem Siegel und nennen die Grundlage (`D-226`). Im Klartextspeicher ist „nicht prüfbar“ oder „Scan steht aus“ nie `Purged`; `basis=seal` nur verschlüsselt oder nach verlorenem Scan. |
| `L-6` | Verschlüsselung und Löschung sind über Bibliothek, CLI und MCP nutzbar. |
| `L-7` | `CryptoShred` widerruft den Schlüssel; der signierte `DeletionProof` v4 ist extern prüfbar. Schlüsselwiderruf allein ergibt nie `Purged`. |
| `L-8` | `LegalHold` führt zu `Restricted`, nie zu `Purged`. Jeder Löschweg, auch `drop_collection`, erfüllt `L-1` bis `L-7` oder meldet „nicht unterstützt“. |
| `L-9` | Die E2E-Abnahme gegen das Release-Binary (`B-1003`) prüft `L-1` bis `L-8` und ist Release-Gate (A-9). |

### 9.3 Öffentliche Schnittstellen (Rust-Fassade, CLI, MCP)

- **Rust-Fassade (`crates/contextra/src/lib.rs`, `I-FAS-2` ≤ 20 Methoden auf `Contextra`, Statisch geprüft in `api_surface.rs`: aktuell 17 Methoden + 2 freie Funktionen `builder`/`open`):** Kernmethoden bleiben stabil; Erweiterungen laufen über geborgte Sub-Handles (`observations()`, `relations()`/`graph()`, `maintenance()`, `compliance()`).
- **CLI (`contextra`):** `ingest`, `search`, `delete` (logisches Retire; der historische 0.x-CLI-Befehl `contextra delete` für physisches Purge wird vor 1.0 sauber auf `contextra erase --stage purged` vereinheitlicht), `erase` (`--stage purged|retired`, Standard `purged`; `--reason <GRUND>`; `--cascade` oder `--keep-derived` für abgeleitete Dokumente; `erase --resume` setzt angenommene, offene Löschungen fort), `purge` (entfernt alle zurückgezogenen Quellen und überschriebenen Fassungen aller Collections physisch, ohne eine Frist abzuwarten; Exit `7` bei Resten), `verify-erased` (`<Quelle>` oder `--bytes <Folge>`, §9.2), `verify-proof` (1.0), `export`/`import` (1.0), `doctor` (inkl. `barrier`/`fua`/`fsync`-Probe und RTC-/NTS-Prüfung in `Regulated`), `wal inspect`, `wal repair`, `eval`, `mcp`. Vollständige Exit-Codes (`D-230`, je `ErrorClass`): `0` Erfolg, `1` intern (auch I/O ohne eigene Klasse, abgelaufener Snapshot, nicht verfügbarer Befehl), `2` Eingabe oder Konfiguration, `3` nicht gefunden (`verify-erased <Quelle>`: Quelle unbekannt), `4` Konflikt, `5` überlastet, `6` degradiert, `7` Integrität, unbekannter Ausgang oder nicht belegte Löschung (Fund bei `verify-erased`; Rest oder Stufe unter dem Ziel bei `erase`, `delete`, `purge`; Kopie unter zweitem Dateinamen bei diesen und `verify-erased`; offene Löschung bei `erase --resume`, `doctor`; gelöschte Daten, die beim Schließen noch auf der Platte liegen, bei jedem Befehl mit gelungenem Auftrag; überfällig Zurückgezogenes bei `doctor`; Befund bei `wal inspect`), `8` Nachweis ungültig (reserviert), `9` Deadline überschritten, `10` Policy-Verletzung (`LegalHold`/`Regulated`), auch je Quelle eines Löschauftrags. Nur `0` ist Erfolg; unbekannte Codes gelten als Fehlschlag. Schlüsselquellen: `--key-file <PFAD>`, sonst genau eine der Variablen `CONTEXTRA_KEY_FILE` oder `CONTEXTRA_PASSPHRASE`; ohne Quelle liegt der Store im Klartext, die Passphrase ist nie ein Argument. Ein Store bleibt, wie er angelegt wurde.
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
- **Plattform-Tiers:** **Tier 1 (Pflicht-Gate 1.0):** Linux `x86_64` und Linux `aarch64`. **Tier 2 (Best-Effort bis Windows-Pilot / 1.2):** Windows `x86_64`, macOS `aarch64` (**Ungeprüft** in CI: aktuell `continue-on-error`).
- **Miri-, Sanitizer-, Loom-/Shuttle- und Messhygiene-Gate (`D-204`, `D-208`, `D-211`, `N-08`):** Miri (Stacked + Tree Borrows) läuft für Pointer-, Buffer-, Codec-, MemTable-, Bloom-, SSTable- (`InMemoryVfs`, `cfg!(miri)`-skaliert, `< 180 s`, **kein** Fake-`fsync` in `contextra-sys`), FFI-Marshaling- und Miri-fähige SIMD-Tests; für OS-Syscall-Wrapper (`contextra-sys`), `contextra-ffi` und native AVX2-/AVX-512-/NEON-Kernels treten ASan (`ASAN_OPTIONS=detect_stack_use_after_return=1:quarantine_size_mb=16:detect_leaks=1`, ohne RSS-Assertions) + UBSan + TSan (`TSAN_OPTIONS=history_size=4:halt_on_error=1`, `chaos_power_cut` via `current_exe()`) + `strace`-`fsync`-Nachweis + reale `x86_64`/ARM64-Differenztests hinzu. `AB-2` (ASan/TSan) läuft auf 10-GB-RAM-Hosts zwingend **target-weise sequenziell** unter cgroup v2 `MemoryMax=6G` (nie `ulimit -v`, da ASan ≥ 16 TB virtuellen Adressraum mappt) und `MemorySwapMax=0`. **Loom-/Shuttle-Grenzen:** Loom 0.7.3 prüft 2–3 Threads unter C11 ohne Load-Buffering (`SeqCst == AcqRel`, kein gemischtes `unpark`+`Condvar`); Shuttle (`0.9.x`, MSRV `<= 1.89.0` lokal geprüft) prüft 4–8 Threads probabilistisch unter PCT. Syscall-, `O_DIRECT`- und Stromausfall-Semantik werden zwingend über TSan, `CrashVfs`, LazyFS und `dm-log-writes`/`dm-flakey` ergänzt. **Verbindliche Benchmark- & Recall-Hygiene:** `MemorySwapMax=0` (0 Swap-Seiten), `no_turbo=1`, Start `< 75 °C`, Pause `≥ 85 °C`, `INVALID ≥ 88 °C`, `n ≥ 5` (Vergleichsläufe `n ≥ 10`), `POSIX_FADV_DONTNEED`-Kaltcache, `HdrHistogram` mit Coordinated-Omission-Korrektur, `cgroup memory.current` für Vergleiche gegen SQLite; das CI-Recall-Gate prüft **geclusterte 384d-Vektoren** (`Recall@10 ≥ 0,98`) und **echte deutsche Embeddings** (`EXP-6`: GermanQuAD, MIRACL-de, GerDaLIR, BEIR, `Recall@10 ≥ 0,95`), nicht 128d-i.i.d.-Zufallsvektoren (Distanzkonzentration).

### 10.2 Release-Gates (A, C)

#### Gate A — Release 1.0 (Verified Core & Compliance Bridge)

| # | Kriterium | Pflichtwert | Entscheidung / Backlog |
| --- | --- | --- | --- |
| A-1 | Stromausfall-Gate: Byte-Offset-Vollmatrix, Sektor-Teilmengen, LazyFS, `dm-log-writes` | 0 verlorene, 0 halbe Commits; ≥ 3.500 Bestätigungen | `D-183`, `D-207` / `B-528` |
| A-2 | Zero-Panic (`R-1`), Unsafe (`R-2`), Ring (`tests/arch`), Determinismus (`D-185`), CRA-SBOM (`R-7`) | alle grün (inkl. Rot-Probe `R-12`) | `D-185`, `D-203` / `B-44` |
| A-3 | Nebenläufiges `upsert`/`erase` & vollständige Generationen | 100 Runden ohne Verlust, 0 Reste | `D-197` / `B-535` |
| A-4 | Store-Kern `Single-Truth-8R` (`D-211`, `D-207 §1.5`), Lesepfad & `INV-ENOSPC-1` | `CSG2`/`ACT7`/`use_mmap` entfernt, `0 tokio` im Store, `AB-1`–`AB-6` revidiert grün (`Block-WA < 6,0×` oder `Blob-V6`, 100 Erases @30k `≤ 5 s`), `O_DIRECT` + `KernelCapabilities` (Linux 5.15/6.8+) nach `EXP-3`, `erase` bei 100 % Füllstand auf `ext4` grün (`RESERVE 20/72/264 MiB`), CoW-FS abgelehnt | `D-196`, `D-201`, `D-207`, `D-211` / `B-539`, `B-546`, `B-50c` |
| A-5 | Kaltstart, RSS, Cross-ISA & SQ8-Edge-Budget | Clean Open `≤ 50 ms` (`Edge`/`Standard`, Kern `≤ 15 ms` + Index `≤ 35 ms`) / `≤ 300 ms` (`Micro`, Kaltcache), Crash-Open (10k) `≤ 500 ms`, Settle(30k) `≤ 10 s`, Search p50 (1T) `≤ 1,5 ms` bis 100k, RSS @100k×384d `≤ 220 MiB` Ziel (`≤ 250 MiB` Hard-Gate, Vektor-RAM `≤ 60 MiB`, `Edge`-Pool-Grenze `450 MiB` / `max_ram_mb 512 MiB`), ARM64-NEON-`u8` grün, Cross-ISA SHA-256 bitgleich | `D-184`, `D-195`, `D-207`, `D-208` / `B-43e`, `B-547`, `B-250`, `B-58`, `B-350`, `B-359`, `B-1062` |
| A-6 | Suche blockiert Tokio-Executor nicht (`ComputePool`) & Pre-Scope-Retrieval | Executor-Timer läuft unter Last; 100 % Recall im SQ8-Crossover | `D-198`, `D-202` / `B-50b`, `B-709` |
| A-7 | Compliance-Krypto & Löschen | Getrenntes Schlüsselmedium `keys/subjects.kdb` (`CryptoShred`), `Hold-DEK`, zweistufiges `verify-erased`, Key-Commitment, Doppel-Checkpoint vor `Purged`, Ed25519-`DeletionProof` extern prüfbar, PII-freies Audit-Log, `LegalHold`→`Restricted`, HPKE-Export, `KeyProvider` ohne Eingabe, `mlock`-Vault (`≤ 512 KiB`), Argon2id `p = 4` (`Edge+`) | `D-191`, `D-203`, `D-207`, `D-208` / `B-202`, `B-300`, `B-301`, `B-302`, `B-535` |
| A-8 | Soak & 30-Tage-Stress-Replay (`A-11a`) & Doku-Gate (`R-13`) | 10/10 `doctor` ohne Befund; 30-Tage-MCAP-/Stress-Replay ohne Regression; `docs_consistency.py` grün | `D-195`, `D-207` / `B-40` |
| A-9 | **Löschkette ohne Reste (höchste Priorität, zuerst zu bestehen)** | `L-1` bis `L-9` aus §9.2.1 grün, inkl. Rot-Probe (`R-12`) | `D-224` / `B-1003` |

**Feldfreigabe (zusätzlich zu Gate A, vor dem ersten Einsatz außerhalb des Labors):** 1.000 harte Stromtrennungen auf R0 und R2 ohne verlorenen bestätigten Commit.

#### Gate B — Release 1.1

Zurückgestellt, keine Zusage (`D-224`). Kein Gate, keine Pflichtwerte.

#### Gate C — Release 1.2 (Schatten-Adaptivität & Großskalierung)

- Jedes Modul in `contextra-adapt` (Velocity-PI: Überschwingen ≤ 20 %, Einschwingzeit ≤ 10 Samples; JSD+Catoni-CUSUM: ≤ 1 Fehlalarm / 7 Tage; Cholesky-LinUCB/FC-TS: ≥ 20 % Ersparnis bei ≤ 1 Pp Qualitätsverlust über ≥ 1.000 Entscheidungen mit 95-%-Bootstrap-CI > 0 via IPS; ≤ 2 % CPU) besteht G3 + G4 (≥ 14 Tage Schattenbetrieb) gegen die feste Baseline (`Cascade`).
- DiskANN (`RAM ≤ max_ram_mb`), RaBitQ (Recall-Verlust ≤ 0,01 bei ≥ 4× kleinerem RAM als SQ8), Stufe-2-Konsolidierung + GASP (-50 % unbelegte Aussagen) bestehen je ihr eigenes G3-/G4-Gate.

---

## Anhang A: Verbindliche Kernkonstanten (einzige Quelle: `contextra-types`, `R-14`)

| Name | Typ | Wert | Status | Begründung |
| --- | --- | --- | --- | --- |
| `STORE_FORMAT` | `u32` | `8` (`Single-Truth-8R` mit `MANIFEST` v3, `D-211`; Zielformat `9` nur für bedingten Fallback `O2` nach `D-207 §1.5`) | `[F]` | Formatbruch vor 1.0 zulässig (`MANIFEST` v1/v2 abgelehnt), danach Migrationspflicht (`D-207`, `D-211`). |
| `MAX_SEARCH_K` | `usize` | `1_000` | `[F]` | Öffentliche API-Suchgrenze (`LOCAL_MAX_SEARCH_K = 10_000` intern). |
| `MAX_INGEST_DOC_BYTES` | `usize` | `10 MiB` | `[F]` | Harte Rohdokument-Grenze vor dem Chunker (`contextra-ingest`). |
| `MAX_RECORD_BYTES_MICRO / EDGE / BASE` | `usize` | `256 KiB / 1 MiB / 4 MiB` | `[F]` | Profilabhängige Record-Grenze (`<= 0,25 · LOG_SEGMENT_BYTES`, `D-201`). |
| `MAX_VISITED_NODES` | `usize` | `10_000` | `[F]` | BFS-/Graph-Obergrenze. |
| `MAX_HYPEREDGE_PARTICIPANTS` | `usize` | `64` | `[F]` | Obergrenze je Hyperkante. |
| `MAX_FILE_BYTES_MICRO / EDGE / BASE` | `u64` | `4 / 16 / 64 MiB` | `[F]` | Harte Dateigrößen-Kappe für `INV-ENOSPC-1` (`D-201`). |
| `LOG_SEGMENT_BYTES_MICRO / EDGE / BASE` | `u64` | `2 / 8 / 32 MiB` | `[F]` | Log-Segmentgrößen, vorab genullt, nie wiederverwendet (`D-207`). |
| `ERASE_RESERVE_MIN_MICRO / EDGE / BASE` | `u64` | `20 / 72 / 264 MiB` | `[F]` | Korrigiert (`B-8`): `>= ceil(1,33 · ceil(1,15 · (2·MAX_FILE_BYTES + LOG_SEGMENT_BYTES + 2·C_max)))` für schrittweises `erase` inkl. `KeyRun` bei vollem Datenträger (`INV-ENOSPC-1`). |
| `IO_ALIGN` | `usize` | `4_096` | `[F]` | Ausrichtung aller versiegelten Dateien, Blöcke, Superblock-Plätze und Format-9-Log-Gruppen (`INV-LOG-1`, `D-207`, `D-208`). |
| `MAX_KEY_BYTES` | `usize` | `128` | `[F]` | Obergrenze generischer, geordneter Struktur-Schlüssel im Index (`INV-KEY-1`, `D-NEU-8`). |
| `INLINE_VALUE_MAX` | `usize` | `128` | `[P]` | Größter direkt im Schlüsselindex gespeicherter Wert ohne Personenbezug (`D-207`). |
| `MAX_WRITERS_MICRO / EDGE / BASE` | `usize` | `256 / 1_024 / 4_096` | `[P]` | Registrierte Writer in `WriterIdempotencyTable` (`64 B/Writer` = `16/64/256 KiB`, ersetzt `IDEMPOTENCY_WINDOW`, `INV-IDEM-2`, `D-NEU-7`). |
| `MAX_LIVE_KEYS_MICRO / EDGE / BASE` | `u64` | `250_000 / 1_500_000 / 10_000_000` | `[P]` | Harte Gesamtschlüsselraum-Grenze (`CommitRefused::KeyspaceFull`, `INV-CAP-1`, `D-NEU-9`). |
| `KEYRUN_MAX_BASE_SHARDS_MICRO / EDGE / BASE` | `usize` | `6 / 10 / 16` | `[F]` | Bereichs-partitionierte Basis-Shards je `≤ MAX_FILE_BYTES` (`INV-ENOSPC-1`, `INV-CAP-1`, `D-NEU-9`). |
| `MAX_ACTIVE_SNAPSHOTS_MICRO / EDGE / BASE` | `u32` | `16 / 64 / 256` | `[P]` | Harte `PinRegistry`-Kappe (`INV-CAP-1`, `D-NEU-9`). |
| `KEYRUN_BLOOM_BITS_PER_KEY` | `u8` | `10` | `[P]` | Cache-Line-Blocked-Bloom je `KeyRunShard` ab Welle 1 (`~1,25 B/Key`, `B-9`). |
| `TOMBSTONE_COMPACT_DENSITY_BPS` | `u16` | `2_000` | `[P]` | Grabstein-Dichte je Delta-Lauf (20 %) für vorzeitigen Basis-Merge (`B-4`). |
| `MAX_TOMBSTONE_SKIPS_BEFORE_HINT` | `u32` | `1_024` | `[P]` | Konsekutive Grabstein-Skips in `ScanCursor` bis Merge-Hinweis (`B-4`). |
| `DIR_LOCK_FILE` | `&str` | `".dirlock"` | `[F]` | Einheitlicher Name der exklusiven Verzeichnissperre (`INV-LOCK-2`, `B-7`). |
| `RELOCATE_PRESSURE_DEAD_RATIO_BPS` / `SPACE_PRESSURE_FREE_PCT` | `u16` / `u8` | `2_500` / `15` | `[P]` | Temporäre Umlagerungsschwelle (25 %) bei `< 15 %` Freiplatz (`B-8`). |
| `WALL_DRIFT_MAX_MS` / `MIN_PLAUSIBLE_UNIX_MS` | `u64` / `i64` | `3_600_000` / `1_735_689_600_000` | `[P]` / `[F]` | Drift-Erkennung (1 h) & RTC-lose Plausibilitätsgrenze (`2025-01-01T00:00:00Z`, `B-6`). |
| `BACKUP_LEASE_MAX_SECS` / `_MICRO` | `u64` | `1_800` / `600` | `[P]` | Höchstlaufzeit einer `BackupLease` gegen dauerhafte Löschblockade (`B-5`). |
| `SCRUB_INTERVAL_DAYS_MICRO / EDGE / BASE / REGULATED` | `u32` | `30 / 14 / 14 / 7` | `[P]` | Zyklus für 0-Write-Wear-Hintergrund-Scrubbing (`INV-SCRUB-1`, `D-NEU-11`). |
| `SCRUB_RATE_MIB_S_MICRO / EDGE / BASE / REGULATED` | `u32` | `2 / 8 / 32 / 16` | `[P]` | Bandbreitengrenze für Hintergrund-Scrubbing (`D-NEU-11`). |
| `MAX_EINTR_RETRIES` | `u32` | `16` | `[F]` | Deterministische Retry-Obergrenze bei `EINTR` (`D-NEU-10`). |
| `GROUP_WINDOW_US_MAX` / `GROUP_MAX_ITEMS` | `u64` / `usize` | `250` / `16` | `[P]` | Sammeln der Spuren P1 bis P3 (`D-187`, `D-207`, `D-209`). Einheit ist **Mikrosekunden**: Ein Solo-Schreiber wartet `0 µs`, ab `≥ 2` parallelen Schreibern höchstens `250 µs`. Der frühere Wert `GROUP_WINDOW_MS = 500` war mit dem Latenzziel „Einzel-Commit `≤ 1,2×` Roh-`fdatasync`“ (gemessen 2,21 ms, `EXP-2`) um Faktor 2000 unvereinbar. |
| `SNAPSHOT_LEASE_SECS` | `u64` | `30` | `[P]` | Höchstlebensdauer eines Lese-Snapshots (`D-207`). |
| `PT_FANOUT` / `PT_ENTRY_BYTES` | `usize` | `32` / `48` | `[P]` / `[F]` | Verzweigungsgrad und Eintragsgröße der strukturteilenden Zeigertabelle; `32` hält eine Pfadkopie bei 1 Mio. Schlüsseln bei vier Ebenen (`INV-VIEW-2`, `D-209`). |
| `KEYRUN_MAX_DELTAS` / `KEYRUN_RESTART_INTERVAL` | `usize` | `4` / `16` | `[F]` / `[P]` | Höchstzahl der Delta-Läufe neben der Basis und Restart-Abstand im Schlüssellauf; begrenzt die Sondierungen je Punktlesen (`D-207`). |
| `MAX_LOCKED_VAULT_BYTES` | `usize` | `524_288` | `[F]` | Obergrenze des `mlock`-Vaults für Schlüsselmaterial (512 KiB; kanonisch in `contextra-types`, von `contextra-sys` re-exportiert, `R-14`, `B-202`, `N-12`). |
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
| `WAL_CHECKPOINT_MAX_BYTES_MICRO / EDGE / BASE` | `u64` | `8 / 16 / 32 MiB` | `[P]` | Commit-Bytes bis zum Hintergrund-Flush, begrenzt die Crash-Open-Zeit (`D-208`, `D-223`). |
| `INSTANT_REPLAY_FRAME_LIMIT` / `REPLAY_BATCH_FRAMES` | `usize` | `2_000` / `256` | `[P]` | Sofort-Replay-Grenze (+ `IndexCatchingUp`) und Batchgröße der Replay-Pipeline (`D-208`). |
| `ARGON2_MEM_KIB_MICRO / EDGE` | `u32` | `19_456 / 65_536` | `[F]` | RFC-9106-/OWASP-Speicherhärte ohne Micro-OOM (`D-203`). |
| `RRF_K` | `f64` | `60.0` | `[F]` | Reciprocal Rank Fusion Konstante. |
| `BM25_K1` / `BM25_B` | `f64` | `1.2` / `0.75` | `[F]` | Standard-BM25-Parameter. |
| `HNSW_M` / `EF_CONSTRUCTION` / `EF_SEARCH` / `RECALL_EF_FLOOR` | `usize` | `16` `[F]` / `200` `[P]` / `64` `[P]` / `128` `[P]` | `[F]/[P]` | HNSW-/ACORN-Basisparameter; `RECALL_EF_FLOOR = 128` ersetzt Notwert 800 (`D-208`). |
| `DECAY_DELETE_THRESHOLD` | `f64` | `0.05` | `[F]` | Zerfallsschwelle für Retire-/Verdichtungskandidaten. |
| `CHARS_PER_TOKEN` | `f64` | `2.5` | `[F]` | Konservative Tokenschätzung (Deutsch + Kennungen). |
| `DEFAULT_TEXT_WEIGHT` / `DEFAULT_VECTOR_WEIGHT` | `f64` | `0.65` / `0.35` | `[P]` | Zielkandidat; Code derzeit `0.65` / `1.0`, Umstellung nach Messung (`D-206`). |
| `PRESSURE_WAL_ELEVATED` / `CRITICAL` | `usize` | `100` / `500` | `[P]` | Rückstau-Schwellen wartender Commits. |
