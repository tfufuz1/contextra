# Contextra – Master-Spezifikation (MSA v3.0)

*Stand 01.12.2026 · Basis: `main` HEAD `a4dfa1e79` (inkl. Audit-/Evidenzstand 01.12.2026) · Ersetzt MSA v2.0 (Rev. 4) · Status: normativ*

> **Verifikationsgrenze.** Statische Prüfung der gesamten Codebasis (alle 22 Crates inkl. 3 verwaister Crates, `Cargo.toml`, `capabilities.toml`, `tools/`, `.github/workflows/`) sowie Auswertung aller protokollierten Evidenz- und Benchmark-Läufe (`evidence/bench-20261201T030735Z-868a64362/`, `evidence/2026-12-01-store-commit-durchsatz/`, `evidence/2026-12-01-wp14-distance-validation/`, `evidence/2026-12-01-wp14b-contention-baseline/`, `benchmarks/results/local_llm_contextra_bench.md`). **In dieser Revision wurden keine neuen Cargo-Läufe ausgeführt.** Aussagen zu Laufzeit, Latenzen und Teststatus stammen ausschließlich aus den genannten Evidenz-Artefakten bzw. direkten Quelltext-Prüfungen am HEAD `a4dfa1e79`.

---

## 0. Lesekarte (kontextschonend)

**Prinzip.** Dieses Dokument ist die alleinige normative Master-Spezifikation. Ein Coding-Agent liest immer §1–§4 und §10 sowie **genau** den Abschnitt seines aktuellen Arbeitspakets (§5–§9) und die dort referenzierten Code-Stellen.

| Aufgabe | MSA-v3.0-Abschnitt | Primäre Quelle / Evidenz |
| --- | --- | --- |
| Jede Aufgabe (Pflichtlektüre) | §1–§4, §10 | `AGENTS.md`, `CLAUDE.md` |
| Was ist als Nächstes zu tun? | §9 | `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` |
| Löschung & Lebenszyklus | §5 | `D-34` in `docs/ENTSCHEIDUNGEN.md` |
| Store, MVCC, Ports, Checkpoint | §6 | `evidence/2026-12-01-store-commit-durchsatz/README.md` |
| Hybrid-Suche, Vector, SIMD, Text, Graph, Rank, MCP | §7 | `evidence/2026-12-01-wp14-distance-validation/`, `benchmarks/results/local_llm_contextra_bench.md` |
| CI, Gates, Benchmarks, Scanner | §8 | `evidence/bench-20261201T030735Z-868a64362/summary.md` |
| Warum gilt Entscheidung X? | Anhang A, B | `docs/ENTSCHEIDUNGEN.md` (Rev. 4) |

**Entfernte tote Referenzen.** Folgende in MSA v2.0 referenzierten Dateien existieren im Repository **nicht** und werden nicht mehr herangezogen: `docs/erasure/00–14`, `KONZEPT-LOESCHKETTE-FUNDAMENT.md`, `docs/README.md`, `docs/REDUCTION_SPEC.md`, `governance/clippy.toml`, `governance/determinism-allow.toml`, `PLAN.md`, `VETOES.md`.

**Nie vollständig laden:** `docs/CONTEXTRA_INTERFACE_SPECIFICATION_20261130.md` (806 KB, generiert) und `docs/crate-coupling-report.md` (191 KB, generiert). Zugriff ausschließlich punktuell per `rg`/`sed -n`.

---

## 1. Produktvision, Zielbild und messbare Ziele

**Auftrag.** Contextra ist eine eingebettete, latenzarme und ressourcenschonende hybride Speicher- und Abrufmaschine (Vector + BM25 + optionaler Graph + gewichtete Fusion) für effiziente Kontext-Versorgung von lokalen und Cloud-LLMs — nutzbar als Rust-Library (`contextra`) sowie als lokaler Stdio-MCP-Server (`contextra-mcp`).

**Explizite Abgrenzung (Soloentwickler-Realität).** Contextra ist **kein** Behörden- oder Geheimdienst-Compliance-Apparat. Es gibt **keine** Ed25519-Löschzertifikate, **kein** `ErasureProfile::Regulated`, **kein** externes Audit-Ledger, **kein** `MediaScrub`/Block-Overwriting, **kein** `LicenseGate`/`FeatureRing::Sovereign` und **keinen** `mlock(FailClosed)`-Zwang. Fokus ist maximale Hebelwirkung bei Retrieval-Qualität, Latenz, RAM-Effizienz, Crash-Sicherheit und Wartbarkeit.

**Messbare Produktziele (in Prioritätsreihenfolge):**

1. **(P1) Retrieval-Qualität & niedrige Latenz für LLMs:** Hybride Suche erreicht oder übertrifft den Recall des besten Einzelsignals (R@1, R@5, MRR auf ≥ 50–100 Queries bei 100 % Korpusabdeckung); parallele Signalausführung (Vector ∥ Text); exakt **1× Hydration nach RRF**; p50-Hybrid-Query im einstelligen Millisekundenbereich (ohne Embedding-Inferenz); echte lokale Embedding- und Reranking-Anbindung (`contextra-infer-ollama` / `contextra-infer-onnx`).
2. **(P2) Ressourcenschonung:** Begrenzter, kalkulierbarer RAM-Fußabdruck — eviction-fähige Posting-Caches mit Byte-Budget in `contextra-text`, echtes `mmap` + SQ8 für Vektoren, keine `O(N+E)`-Deep-Clones in `contextra-graph`, kein erzwungenes 8-MiB-Erasure-Journal beim Boot, keine ungenutzten Hintergrund-Tasks.
3. **(P3) Crash-Sicherheit & saubere Concurrency:** Kein Datenverlust bestätigter Commits (WAL + Manifest v2 + `fsync` + echte OS-`DirLock` via `File::try_lock`), strikte Snapshot-Isolation über `last_applied_seq` (nie `u64::MAX` im Query-Pfad), deadlock-freie Lock-Ordnung, cancel-sicherer Group-Commit.
4. **(P4) Ehrliche, pragmatische Löschung:** `delete` = Tombstone (sofort unsichtbar ab nächster `seq`, physisch bereinigt durch reguläre Compaction/Index-Kompaktierung); `drop_collection` = konsistente Bereinigung über alle aktiven Indizes (LSM, Text, Vector, Graph). Garantiegrenze (`AGENTS.md` Regel 8): Dateisystem- und Anwendungsebene, keine Aussagen über SSD-Wear-Leveling, OS-Swap, CoW-Snapshots oder externe Backups.
5. **(P5) Wartbarkeit & Produktionsreife:** 0 Panics im Produktionspfad (realer Ist-Stand am HEAD: **3** `.expect()`-Stellen in `crates/contextra-graph/src/csr/inner/cow.rs:176,183,283`, nicht 2.533!), `unsafe` strikt auf `contextra-sys` und `contextra-simd` isoliert (realer Ist-Stand in `contextra-store`: **0**, nicht 1!), schnelle Release-Builds (`lto = "thin"` Default), grüne CI für alle produktiven Crates.

---

## 2. Quellen und Rangfolge

Bei Widerspruch gilt strikt die niedrigere Rangzahl:

| Rang | Quelle | Rolle |
| --- | --- | --- |
| 1 | `docs/SPEC.md` (MSA v3.0) | Alleinige normative Master-Spezifikation. |
| 2 | `docs/ENTSCHEIDUNGEN.md` (Rev. 4) | Verbindliches Entscheidungsregister (`D-01`…`D-36`), synchron mit MSA v3.0. |
| 3 | `capabilities.toml` | Ring, Klasse, erlaubte interne Abhängigkeiten (Drift zu §3 wird in Phase R0/R3 geschlossen). |
| 4 | Code am HEAD mit grünen Tests | Ist-Zustand. Abweichung von Rang 1 ist ein Defekt oder ein offenes WP in §9. |
| 5 | Informative / historische Dokumente | `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (Evidenz-Basis), `docs/contextra-quelle-der-wahrheit.md`, `docs/contextra-stabilisierung-implementierungsspezifikation.md`, `docs/contextra-loeschkette-spezifikation-ist-stand.md`, `docs/contextra-dogfooding-implementierungsspezifikation.md`, `docs/CONTEXTRA_PLATFORM_COMPAT_SPEC.md`, `docs/implement/*`, generierte Berichte. **Keines dieser Dokumente überstimmt Rang 1.** |

---

## 3. Ziel-Architektur, Crate-Karte & Rückbau-Entscheidungen

### 3.1 Ziel-Crate-Karte (nach Konsolidierung)

| Crate | Ring/Klasse | Zweck (Soll) | Erlaubte interne `[dependencies]` | Unsafe |
| --- | --- | --- | --- | --- |
| `contextra-types` | 0/B | Gemeinsame Typen (`DocId`, `TxId`, `TenantId`, `ContextraError` ≤ 24 B) | – | verboten |
| `contextra-ports` | 0/B | Traits (`Clock`, `Rng`, `Vfs`, `StorageEngine` mit `Bytes`-Scan) | `types` | verboten |
| `contextra-sync` | 0/A | Einheitliche Sync-Fassade (`parking_lot`/`loom`, ersetzt auch `store/src/sync.rs`) | – | verboten |
| `contextra-mvcc` | 0/B | Snapshot-Isolation, SSI inkl. Prefix-Tracking, Pins | `ports`, `sync`, `types` | verboten |
| `contextra-sys` | 0/A | OS-Primitiven: `mmap`, `DirLock` (`File::try_lock`), `write_atomic`, `sync_dir`, `PlatformCaps` | – | **Insel** |
| `contextra-simd` | 0/A | AVX2/AVX-512/NEON Distanzkerne + integrierte NaN/Inf-Prüfung | `types` (optional) | **Insel** |
| `contextra-crypto` | 0/A | Verschlankt (~800–1.000 LOC): optionales `encryption-at-rest` (`KeyManager`, `WalHmac`) | `ports`, `types` | verboten |
| `contextra-vector` | 0/A | HNSW, SQ8, echtes `mmap`, ACORN (ohne `RaBitQ`; `diskann` klar `experimental`) | `mvcc`, `ports`, `simd`, `sys`, `types` | verboten |
| `contextra-text` | 0/A | BM25/WAND, `GermanMorphTokenizer`/`compound_splitter`, LRU-begrenzte Posting-Caches | `ports`, `types` | verboten |
| `contextra-graph` | 0/A | Schlanker CSR Base+Delta, Zero-Copy-Snapshot-PPR, Hyperedges | `ports`, `types` | verboten |
| `contextra-rank` | 0/A | Gewichtetes RRF, Score-Normalisierung, `ProvenanceRecord` | `ports`, `types` | verboten |
| `contextra-store` | 1/B | LSM, WAL (CRC-32 IEEE Default), Manifest v2, Compaction, MemTable-Shards | `crypto`, `mvcc`, `ports`, `sync`, `sys`, `types` | verboten |
| `contextra-checkpoint` | 1/B | Schlankes Store-Backup mit explizitem Index-Rebuild-Vertrag beim Restore | `ports`, `types` | verboten |
| `contextra-engine` | 3/C | Collections, parallele Hybrid-Suche, 1× Hydration, RoaringBitmap-Filter, `drop_collection` | `checkpoint`, `graph`, `mvcc`, `ports`, `rank`, `store`, `text`, `types`, `vector` | verboten |
| `contextra` | 4/C | Schlanke Public-Facade + Builder direkt über `contextra-engine` (nach Auflösung von `db`) | `engine`, `ports`, `types` | verboten |
| `contextra-mcp` | 4/C | Stdio-MCP-Server (ADR-010: kein HTTP) mit einheitlichem Tenant-Scope & echten Embeddern | `contextra`, `ports`, `rank`, `types` (+ optional `infer-*`) | verboten |
| `contextra-infer-ollama` | 2/A (opt.) | Lokaler Ollama-Client für Embeddings, Reranking (nach `futures`-Dep-Fix im Workspace) | `ports`, `types` | verboten |
| `contextra-infer-onnx` | 2/A (opt.) | Optionaler In-Process-ONNX-Embedder & Cross-Encoder-Reranker | `ports`, `types` | verboten |
| `contextra-testkit` | Tooling/T | Mocks, `CrashVfs`, `FaultVfs`, Referenzmodell | `ports`, `types` | verboten |
| `contextra-bench` | Tooling/T | Benchmarks & End-to-End-RAG-Harness | `contextra`, `ports`, `rank`, `store`, `text`, `types`, `vector` | verboten |
| `tests/arch` | Tooling/T | Layering- & Unsafe-Insel-Gate gegen `capabilities.toml` (als Workspace-Mitglied) | `toml`, `serde` | verboten |

### 3.2 Verbindliche Rückbau-Entscheidungen (Altlasten-Bereinigung)

Folgende Komponenten sind als Ballast, Redundanz oder Architektur-Bremse identifiziert und werden nach §9 zurückgebaut:

1. **`crates/contextra-durable-fs/` (1.910 LOC `src/` + 1.264 LOC `tests/`) — entfernen (`D-27`):** 0 Abhängige im Workspace; dreifache Duplikation (`durable-fs` vs. `store/io_seam.rs` vs. `vector/persistence/durable.rs`). OS-Primitiven werden als eine kleine gemeinsame Schicht in `contextra-sys` konsolidiert.
2. **`crates/contextra-db/` (2.089 `.rs` LOC, davon 740 Zeilen `#[cfg(test)]` in `lib.rs`) — auflösen (`D-28`):** Reiner Pass-Through-Shim auf `contextra-engine` plus tote Module (`homeostat.rs` 58 LOC, `pid_latency_controller.rs` 134 LOC, `multistep.rs` 442 LOC mit `Clock`-Bypass-Bug in `:190`, `volatile_vault.rs` 592 LOC, leere Feature-Flags `reranking`/`coherence-bonus-fusion`/`edge-reinforcement-learning`). `contextra` und `contextra-bench` binden direkt `contextra-engine`; erhaltenswerte Integrationstests wandern nach `crates/contextra/tests/`.
3. **`crates/contextra-crypto/` Tote/Legacy-Module (~4.350+ LOC / ~67 % von `src/`) — entfernen (`D-29`):** `deletion_proof/` (1.447 LOC), `kv_shredding.rs` (613 LOC), `revocation_log.rs` (531 LOC), `audit_chain.rs` (430 LOC), `ed25519_proof.rs` (244 LOC), `aead.rs` (190 LOC), `dek.rs` (153 LOC), `secret.rs` (144 LOC), `erasure_root.rs` (74 LOC), `anti_tamper::Blake3Chain`, ungenutzte `wal_crypto`-Stubs (`KmsProvider`, `LocalKeyManagerKms`, `EncryptedWal`, `CloudEgressGuard`), `kdf::{KdfParams, KdfHeader, derive_key_argon2id}`. Damit entfallen **`ed25519-dalek` / `curve25519-dalek` (behebt `RUSTSEC-2026-0620` vollständig!)**, das ungenutzte `lru = "0.16.4"` (behebt `RUSTSEC-2026-0253` im Crypto-Pfad!), `argon2`, `regex`, `blake3`, `bincode`, `serde_json`, `parking_lot`, `ahash` sowie `default = ["legacy-erasure", "test-utils"]`.
4. **`crates/contextra-sys/src/{vault.rs, mlock.rs}` (603 LOC) — entfernen (`D-30`):** 0 Produktionsaufrufer im Workspace (`VaultBuffer` zudem mit `Vec<u8>`-Alignment-Bug bei `munlock`).
5. **`LicenseGate` / `FeatureRing` / `PerformanceProfile::Compliance`-Plumbing — entfernen (`D-31`):** `ports/src/license.rs`, Lizenz-Checks in `ports/src/plugin.rs`, `DeploymentTier::EnterpriseRegulated`, `AuthorizedRing` in `engine/src/contextra_impl/lifecycle.rs`, `OpenFastGate` in `contextra/src/builder.rs:374-377`. Behebt den akuten Live-Bug, dass `ContextraBuilder::new(dim).with_performance_profile(PerformanceProfile::Compliance).build()` derzeit bedingungslos mit `no valid activation found for feature ring Sovereign` fehlschlägt!
6. **`crates/contextra-ingest/` (21.039 LOC, nicht im Workspace) — aus dem Kern-Repo auslagern/entfernen (`D-32`):** Zieht 12 fehlende schwere Parser-Abhängigkeiten (`lopdf`, `cfb`, `html5ever`, `calamine`, `mail-parser`, `zip`, `quick-xml`, …) und kompiliert nicht gegen `Cargo.toml`. Für lokales RAG/Dogfooding genügt ein schlanker Code-/Markdown-/Text-Chunker ohne schwere C-/Parser-Supply-Chain.
7. **Tote Ring-0-RAG-Module (~7,7k LOC) — entfernen (`D-33`):**
   - `contextra-rank` (~2.275 LOC): `dibud/`, `explain.rs`, `metrics.rs`, `fusion/global.rs`, `calibration/{conformal,platt}.rs`, `drift.rs`, `local_types.rs` (0 Produktionsaufrufer).
   - `contextra-graph` (~4.900 LOC): `apprh/`, `session_dag.rs`, `tl_hfd/`, `consistency_enforcement.rs`, `edge_reinforcement*.rs`, `entity_extraction.rs`, `provider.rs`, `provenance.rs`, `hyperedge_suggest.rs`, `ppr_stream.rs` (0 Produktionsaufrufer).
   - `contextra-vector`: `quantize_rabitq.rs` (525 LOC, 0 Produktionsaufrufer, $O(D^3)$ Gram-Schmidt).
8. **Workspace-Altlasten entfernen:**
   - `Cargo.toml`: toter Alias `contextra-index` (`:97`), ungenutztes `flatbuffers = "24.3"` (`:62`).
   - `.cargo/config.toml`: toter `xtask`-Alias.
   - `clippy.toml`: tote `governance/`-Verweise.
   - Root `tests/layering.rs` & `tests/unsafe_islands.rs` (im virtuellen Workspace nie kompiliert, verweisen auf fehlendes `tools/gate_g1_layering.py` und `walkdir`).
   - `contextra-store/Cargo.toml`: ungenutzte `memmap2`, `uuid`.
   - `contextra-checkpoint/Cargo.toml`: doppeltes `serde_json`.
   - `contextra-engine/Cargo.toml`: fehlendes Feature-Forwarding `auto-extraction-opt-out = ["contextra-types/auto-extraction-opt-out"]` ergänzen.

### 3.3 Architektur-Regeln für Abhängigkeiten

1. `[dev-dependencies]` dürfen nur `contextra-testkit` und niedrigere Ringe enthalten, nie höhere.
2. `contextra-testkit` darf in keinem `[dependencies]` eines Produktions-Crates stehen (`release-feature-boundary`-Check).
3. Neue interne Kanten aktualisieren im selben PR `capabilities.toml`, §3.1 und Anhang A (geprüft durch `tests/arch`).

---

## 4. Globale Engineering-Regeln (R-1 bis R-9)

- **R-1 Lints & Zero-Panic.** Workspace-Lints (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock` = `deny`) gelten in jedem Produktions-Crate. **Realer Ist-Stand:** Nicht 2.533, sondern exakt **3** produktive `.expect()`-Aufrufe existieren im gesamten Workspace (`crates/contextra-graph/src/csr/inner/cow.rs:176,183,283`) → in Phase R2.4 auf **0** abbauen.
- **R-2 Unsafe-Inseln.** `#![forbid(unsafe_code)]` in allen Crates außer `contextra-sys` und `contextra-simd`. Jeder `unsafe`-Block trägt `// SAFETY:`. **Realer Ist-Stand:** `contextra-store` hat **0** `unsafe`-Blöcke (`crates/contextra-store/src/erasure/pending.rs:151` enthielt lediglich das String-Literal `"unsafe path"`).
- **R-3 Determinismus.** Zeit über `Clock`-Port, Zufall über `Rng`-Port, IDs über `IdGen`. `std::collections::HashMap`/`HashSet` bleiben per `clippy.toml` verboten; deterministische Formate nutzen `BTreeMap`/`BTreeSet`. `contextra-testkit/src/bench_support.rs:18,48,87` wird auf `Clock`/Konfiguration umgestellt.
- **R-4 I/O & Durable Write.**
  1. Produktive OS-Primitiven (`DirLock` via `File::try_lock`, `write_atomic`, `sync_dir`, `PlatformCaps`) liegen zentral in `contextra-sys`; `Vfs`/`StoreIo` kapseln die testbare Seam.
  2. **Durable-Write-Protokoll:** Temp-Datei `.{ziel}.{pid}.{zähler}.tmp` (`AtomicU64`-Zähler, `create_new`) → `write_all` → `sync_all` → `rename` → `sync_dir`. Nach fehlgeschlagenem `fsync` ist der Handle irreversibel vergiftet (`Poisoned`).
  3. **Windows (Tier 2):** Kein stilles `Ok(())` bei fehlendem Verzeichnis-Sync — typisiertes `DurabilityError::DirSyncUnavailable` propagieren.
- **R-5 Nebenläufigkeit & Lock-Ordnung.** Ring 0 ohne `tokio`; kein `.await` unter Sync-Lock; keine unbeschränkte I/O unter Reader-blockierenden Locks. Die Lock-Hierarchie des Stores (`lsm/lock_order.rs`) wird **widerspruchsfrei** an den realen Code angepasst (Inversionen `flush_mutex → commit_mutex` in `compaction.rs:21,60` und `commit_mutex → intent_locks` in `write.rs` auflösen; `pending_commit_queue`, `wal`, `last_hmac` registrieren) und unter `debug_assertions` geprüft.
- **R-6 Fehlerdesign (`ContextraError` ≤ 24 B).** `ContextraError` (`crates/contextra-types/src/error.rs`, aktuell 72 B / 43 Varianten) wird verschlankt: große Payloads (`WalTruncationDetected` 64 B, Dual-`String` 48 B) boxen; `Bincode` und tote/deprecated Varianten (`GraphRepairFailed`, `HnswConnectivityDegraded`, `Cluster`, `ModelLoad`, `Plugin`, `KvQuantization`) entfernen; `Poisoned` und `DurabilityOutcomeUnknown` typsicher (nicht als `Storage(String)`) bis an die Crate-Grenze führen.
- **R-7 Supply Chain & Dependencies.** Unmaintained Crates `bincode 1.3.3` (`RUSTSEC-2025-0141`) und `fxhash 0.2.1` (`RUSTSEC-2025-0057`) durch explizite Binär-Codecs bzw. `ahash` ersetzen; `tokio` mit minimalen Feature-Sets pro Crate statt `features = ["full"]` in `Cargo.toml:65`; `deny.toml` bereinigen (tote `paste`/`rustls`-Einträge und falsche Kommentare entfernen, Ablaufdaten pflegen).
- **R-8 Prüfsummen.** CRC-32 IEEE (`crc32fast`) für WAL, Manifest, SSTable und Vector-Header; `blake3` für Vollintegrität von Snapshot-Dateien.
- **R-9 Build-Profile & Test-Hygiene.** `[profile.release]` nutzt `lto = "thin"` und Standard-Codegen-Units für schnelle Entwickler-/Benchmark-Iterationen; `lto = "fat"` + `codegen-units = 1` wandert in ein explizites `[profile.release-dist]`-Profil. Integrationstests in allen Crates (analog `contextra-store` auf 8 Binaries) über `autotests = false` konsolidieren, um 3600s-Link-Timeouts zu verhindern.

---

## 5. Pragmatisches Lösch- und Lebenszyklusmodell (ersetzt v2.0 §5)

### 5.1 Entscheidung: Rückbau des Behörden-Löschapparats (`D-34`)

Der in v2.0 spezifizierte Hochsicherheits-Erasure-Apparat (~10,9k LOC Produktionscode + ~4,35k LOC Testkit/Tests: `StoreErasureKernel` mit 8-MiB-Boot-Journal, `ErasureLedger`, `PendingDelete`-Saga, `ErasureWorker`, `ReadGate`-Protokoll, `ErasureProfile::Regulated`, `MediaScrub`, `DeletionProof`) war am HEAD ohnehin unverdrahtet (`LayerRegistry` leer, `GraphErasure`/`CheckpointErasure` nicht existent, `Regulated` wirkungslos) und verursacht spürbare Boot-/Hot-Path-Kosten (`open_early` allokiert 8 MiB + 3 Syncs bei jedem Start; `contextra-text/src/inverted/index_struct.rs:700-701` zieht bei jeder BM25-Suche 2× `RwLock::read()` + Clones).

Er wird stufenweise (Phase R1.4) abgebaut und durch ein **einfaches, atomares, lückenloses Anwendungsmodell** ersetzt:

1. **`delete(doc_id)`:**
   - Schreibt einen Tombstone in LSM-Storage (`seq = delete_seq`).
   - Markiert/entfernt den Eintrag synchron in den aktiven RAM-Indizes (HNSW `deleted_nodes` + Nullen des Vektor-Slots, Text-Index Tombstone, Graph-Kanten-Invalidierung).
   - **Garantie:** Sofort unsichtbar für alle Reads mit `seq > delete_seq`. Physische Entfernung aus SSTables, Posting-Listen und HNSW-Snapshots erfolgt bei regulärer Compaction bzw. `compact()`.
2. **`drop_collection(name)`:**
   - Sperrt/entfernt das Collection-Handle aus dem Registry-Lookup (Namenswiederverwendung erst nach Abschluss).
   - Führt atomares Präfix-Delete im LSM durch (Dokumente, `__txt:`, `__graph:`, `__rel:`, Metadaten).
   - Droppt alle zugehörigen RAM-Indizes und löscht persistierte Index-Dateien (`hnsw.idx`, etc.) synchron.
3. **`compact()` / `vacuum()`:**
   - Expliziter API-Aufruf zur sofortigen physischen Bereinigung (LSM Full-Compaction ohne Tombstone-Retention, HNSW-Compact-Rewrite ohne `deleted_nodes`, Text-Segment-Compaction).

### 5.2 Ehrliche Garantiegrenze (`AGENTS.md` Regel 8)

Contextra garantiert die logische Unauffindbarkeit ab `delete`/`drop_collection` und die physische Entfernung aus allen Contextra-Dateien nach `compact()`/Compaction. **Nicht** abgedeckt sind Betriebssystem-Swap, Core-Dumps, SSD-Wear-Leveling, Dateisystem-Snapshots (APFS/btrfs/ZFS/ReFS) oder externe Backups. Für Schutz ruhender Daten auf Dateiebene steht optionales `encryption-at-rest` (AES-256-GCM-SIV via `KeyManager`) bereit.

---

## 6. Storage Engine, MVCC & Ports (`contextra-store`, `contextra-mvcc`, `contextra-ports`)

### 6.1 Verifizierter Evidenzstand (01.12.2026)

Auf realem Blockmedium (`ext4`, `/dev/vda`, `evidence/2026-12-01-store-commit-durchsatz/`) erreicht `contextra-store`:
- **Syscalls:** **1,00 `fsync`/Commit** (Einzel-Writer), **25,6 Commits/`fsync`** bei 32 parallelen Writern (5 `fsync`s für 128 Commits); `fsync_syscall_check` bestanden (428 `fsync`s).
- **Vs. `redb`:** `sequential_write` **1,26×**, `mixed_workload` **1,68×**, `random_read` **0,81×** (schneller als `redb`!), `range_scan` **3,15×** (Ziel ≤ 1,5× verfehlt wegen Allokationen in `contextra-ports`).
- **D-04 bestätigt:** `LsmConfig::default()` setzt `wal_flusher_window_micros: Some(0)` (0,15 µs); `flusher_fsync` dominiert Einzel-Commits mit 71,5–73,0 % (~295 µs total).

### 6.2 Verbindlicher Befund- und Soll-Katalog (`S-01` bis `S-07`)

| ID | Befund am HEAD (Beleg) | Soll-Behebung |
| --- | --- | --- |
| **S-01** | **`memtable::shard_for` (`store/src/memtable.rs:203-250`):** `((val * 16) / 65536) == b0 >> 4` verwirft Byte 1 mathematisch; **100 % aller Tenant-Keys (`t:...`) landen auf Shard 7**; Hash-Band `[b"__", b"_\x60")` verletzt globale Monotonie und funktioniert in `shard_range_for_bounds` nur zufällig wegen FNV-1a `% 16 == 5`. | Korrektes Sharding (entweder Hash-Sharding über vollen Key + k-Way-Merge über Shards beim Range-Scan oder saubere Bereichsteilung ohne zufällige Kollisionen); Monotonie-/Verteilungstest grün. |
| **S-02** | **`DirLock` (`PLAT-F04`):** Führt auf keinem OS einen echten File-Lock aus (öffnet nur `.dirlock` und löscht sie beim Drop). | Echter exklusiver OS-Lock über `std::fs::File::try_lock()` (Rust 1.89) in `contextra-sys`. |
| **S-03** | **Group-Commit, Lock-Ordnung & Flusher:**<br>1. `LeaderCancelGuard::drop` (`write.rs:768-780`) nutzt `try_lock()` → bei Follower-Kollision permanenter Livelock.<br>2. Lock-Inversionen: `compaction.rs:21,60` (`flush_mutex → commit_mutex`) und `write.rs` (`commit_mutex → intent_locks`) verletzen `lock_order.rs:48-57`; `pending_commit_queue`, `wal`, `last_hmac` unregistriert.<br>3. `commit_tests.rs:391` hat invertierte Assertion gegen Testnamen.<br>4. `wal/flusher.rs:348-358` wirft beim Poison-Drain `Truncate`/`Scan`/`Rewrite`-Commands weg; `guards_len == 0`-Zweig (`:397`) hebelt D-04 aus; Drain-Schleife dupliziert; `flusher_last_hmac` tot. | 1. Synchrones `parking_lot::Mutex` statt `try_lock` im Cancel-Guard.<br>2. `lock_order.rs` an reale Aufrufpfade angleichen und in `debug_assertions` erzwingen.<br>3. `commit_tests.rs:391` ehrlich umbenennen/bereinigen; `commit_mutex` über `fsync` (D-26 Option B) dauerhaft akzeptiert, solange ≥ 20 Commits/`fsync` bei Multi-Writer erreicht werden.<br>4. Poison-Drain lehnt nur `Append` ab und behält Control-Commands in `pending_cmd`; `flusher.rs` deduplizieren. |
| **S-04** | **`DurabilityMode` & Commit-Allokationen:** `WalNoHmac` und `MemoryOnly` rechnen trotzdem volles HMAC-SHA256 (`write.rs:508,545,927`, `group_commit.rs:27`, `wal/hmac.rs:152-175`); 4–5× Key/Value-Clones je Commit + unbedingtes `all_wal_entries.clone()` (`write.rs:947`). | Default-WAL nutzt CRC-32 IEEE (HMAC nur bei aktivierter Verschlüsselung); `MemoryOnly` umgeht WAL komplett; `Bytes`-Zero-Copy im Write-Pfad + bedingtes Observer-Cloning. |
| **S-05** | **`StorageEngine` Port (`ports/src/storage.rs`) & Scan:** `Vec<(Vec<u8>, Vec<u8>)>` erzwingt 1.000 Kopien je 500er-Scan (`read.rs:218`, 242 KB DHAT, 3,15× `redb`); `BoxFuture` auf jedem Call (2,2 KB/Commit); `_per_source_limit` (`scan.rs:90`) tot; `scan_prefix_at` setzt `check_accumulator = false` (`read.rs:254`, umgeht 100k-Limit); `scan_prefix_tracked` ruft `ReadSet::record_prefix` (`mvcc/src/ssi.rs:105`) nicht auf. | `scan`/`scan_prefix` auf `(Bytes, Bytes)` (`Vec<(Bytes, Bytes)>` oder `BoxStream`) + Limit-Pushdown in SSTable/MemTable + aktiver Accumulator-Guard + `ReadSet::record_prefix` in `scan_prefix_tracked` (Ziel: `range_scan` ≤ 1,5× `redb`). |
| **S-06** | **Store-Test-Stabilität & `io_seam.rs`:** 17+1 rote Tests (`io_seam.rs` 24/20 Direct-FS-Guard, 2 kaputte Fixtures, 5 Timing-Flakes, 3 Dir-Lock-Kollisionen, 1 FD-Leak, 3 Root-Effekte); `copy_durable` (`io_seam.rs:414`) lädt ganze Datei in `Vec<u8>`; verbleibende `tokio::fs`-Stellen (`wal/mod.rs`, `lsm/engine.rs`, `scanner/*`). | Alle 17+1 roten Store-Tests fixen (Latches statt Sleeps, `TempDir` pro Run, Non-Root-Handling); `copy_durable` streaming; `tokio::fs` im Store-Produktionscode auf `StoreIo` umstellen. |
| **S-07** | **`contextra-checkpoint`:** Unverdrahtet; `hardlink_cloner.rs:223` kopiert `.tmp`-Dateien ohne `fsync`; `#[cfg(feature = "mvcc")]` (`:50-55`) tot; `restore_checkpoint` (`store.rs:791`) setzt nur LSM zurück, nicht Vector/Text/Graph. | `.tmp`-Exclusion + `fsync`; toten `mvcc`-Block entfernen; klarer Restore-Vertrag: LSM auf `tx_id` zurücksetzen + deterministischer Index-Rebuild für Vector/Text/Graph. |

---

## 7. RAG-Speicherkerne & Abruf-Hot-Path

### 7.1 Hybrid-Search & Engine (`contextra-engine`)

Ablauf: `Collection::query()` → `HybridQueryBuilder::execute_with_report()` (`builder_exec.rs:41-85`) → `hybrid_search_with_query_and_report_at()` (`hybrid/query.rs:72-191`) → `contextra_rank::fusion`.

| ID | Befund am HEAD (Beleg) | Soll-Behebung |
| --- | --- | --- |
| **R-01a** | **Sequentielle Signalausführung:** `hybrid/query.rs:131-171` wartet Vector (`L131`), Text (`L145`) und Graph (`L160`) nacheinander ab (entgegen Doku in `hybrid/mod.rs:3`). | Vector und Text laufen parallel (`tokio::join!`) auf demselben gepinnten Snapshot `seq`. |
| **R-01b** | **3× Hydration & Adaptive-Re-Hydration:** `hydrate.rs:18-115` lädt und JSON-parst jedes Dokument pro Signal vor der Fusion einzeln aus dem LSM; Adaptive Oversampling (`query.rs:223-274`) wiederholt dies komplett. | RRF fusioniert ausschließlich `(DocId, Score)`. Nur die finalen Top-`k` (bzw. Top-`rerank_k`) werden **genau 1×** nach RRF hydratisiert. |
| **R-01c** | **Snapshot-Isolation-Verletzung & N+1 in `supersedes`:** `hybrid/query.rs:566-577` / `links.rs:216-240` liest `get_links(doc_id)` mit `u64::MAX` statt `seq` nach bereits erfolgter Hydration. | Link-/Supersedes-Prüfung nutzt bereits hydratisierte Metadaten bzw. `get_at_seq(..., seq)` — **niemals `u64::MAX`**. |
| **R-01d** | **Full-Collection-Scan bei Filtern:** `filtered.rs:41-58, 123-173` lädt bei jedem Filter und selbst bei `estimate_filter_selectivity()` die **gesamte Collection** aus dem LSM und parst jedes Dokument; Filter werden in `query.rs:105` und `builder_exec.rs:137-153` doppelt ausgeführt. | Leichtgewichtiger `RoaringBitmap`-Metadaten-/Tag-/MemoryType-Index pro Collection (gepflegt bei Write/Delete), echte Stichproben-Selektivität und einfache Filter-Ausführung. |
| **R-01e** | **Korrektheits- und Leak-Bugs:**<br>1. `builder_exec.rs:111-115` verwirft alle Graph-Anchors nach dem ersten.<br>2. `builder_exec.rs:51-55, 324-396` (ACORN) liest `snapshot_seq()` ohne bzw. vor Checkpoint-Pin (TOCTOU).<br>3. `hybrid/query.rs:76` ignoriert `_on_signal_failure`.<br>4. `auto_extraction.rs:155-228`: `AUTO_EXTRACTION_REGISTRY` ist ein unbegrenzt wachsendes globales `LazyLock` mit Raw-Pointer-Key (`Arc::as_ptr` → ABA-Cross-Tenant-Bug).<br>5. `relate_bidirectional` (`relate.rs:91-97`) nutzt 2 separate Tx; `relate_n_ary` (`:107-210`) ignoriert `predicate` und vergisst `record_keys_with_old_values`. | 1. Alle Anchors durchreichen.<br>2. Checkpoint vor jedem Query-Typ pinnen.<br>3. `on_signal_failure` verdrahten; totes `_elapsed` (`builder_exec.rs:260`) aufräumen.<br>4. `AutoExtraction`-Konfiguration direkt als Feld in `Collection` speichern; `NoopLlmGenerator` nur als Test-Stub.<br>5. `relate_bidirectional` in eine atomare Tx; `relate_n_ary` mit `predicate`-Persistenz, ohne `as u32`-Truncation und mit Rollback-Recording. |

### 7.2 Vektor-Engine & SIMD (`contextra-vector`, `contextra-simd`)

- **Kernfokus:** **HNSW + SQ8-Quantisierung + echtes `mmap` + ACORN-Pre-Filtering**.
- **Fixes:**
  - `diskann/vector_index_impl.rs:184` Compile-Fehler (`u64_to_usize` auf `usize`) sofort beheben.
  - `experimental-diskann` in `Cargo.toml:48` und `mmap_toctou_test` (`Cargo.toml:128`) muss `"mmap"` aktivieren (sonst lädt DiskANN die Datei als `Vec<u8>` in den Heap!). Solange DiskANN $O(N \cdot P)$-Inserts und No-op-Transaktionen hat (`vector_index_impl.rs:40,105-151`), bleibt es `experimental`.
  - 2 rote Mmap-Tests (`mmap_malformed_data_test`, `mmap_neighbor_validation`) beheben.
  - `search_layer_with_context` (`hnsw/core_search.rs:54-171`): keine Arena-Mutation (`try_relink_pruned_neighbors`) im Read-Pfad; Scratch-Buffer statt Per-Node-`Vec<u32>`; `HnswErasure::on_gate` Memory-Leak entfernen.
  - **RCU-Entscheidung (Update zu `D-15`):** `wp14b` zeigte auf 2 vCPU kein Lock-Problem (p99-Verhältnis `1,00 / 0,93 / 0,97`). RCU-/Epoch-Umbau erfolgt **nur**, falls eine Re-Messung auf ≥ 8 dedizierten Kernen echten Reader-p99-Anstieg nachweist (`D-35`).
  - **SIMD:** `vector_trusted` erfüllt mit `0,89×–0,97×` `simd_auto` bereits das ≤ 1,2×-Ziel (`wp14`). `compute_distance` (untrusted, `1,55×`) wird durch integrierte NaN/Inf-Prüfung im SIMD-Kernel auf ≤ 1,2× gesenkt. `KernelTable` auf `pub(crate)`; Legacy-`u8`-Wrapper mit stillem `zip` deprecaten; `all_finite_neon` auf `aarch64` kompilieren.

### 7.3 Volltext-Engine (`contextra-text`)

| ID | Befund am HEAD (Beleg) | Soll-Behebung |
| --- | --- | --- |
| **R-02a** | **Kritischer `'0'`-Prefix-Bug (`wand.rs:295-302`):** `take_while(\|&b\| b != b'0')` schneidet bei Collection-Namen mit `'0'` (z. B. `"col_0"`, `"bench_100k"`) den Präfix mitten im Namen ab → jede BM25-Query scannt fremde Collections! | Expliziten Collection-Tombstone-Prefix ohne `take_while` konstruieren. |
| **R-02b** | **$O(N^2)$-Write-Amplification (`index_struct.rs:382-394`, `posting_list.rs:177-194`):** Bei jedem einzelnen Dokument-Insert wird für jeden Term die gesamte Posting-Liste geladen, geklont, neu block-gemaxt und komplett als `plb:{term}` überschrieben. | Delta-/Buffered-Posting-Updates im RAM mit gebatchtem Segment-Flush + Merge bei Compaction (amortisiert $O(1)$ je Posting). |
| **R-02c** | **Unbegrenzter RAM & Rollback-Nuke (`posting_list.rs:358-430`, `index_struct.rs:386,643-648,793`):** `ResidentPostingIndex` hat kein LRU-/Byte-Budget (`stats()` meldet `0`); `upsert_document` mutiert vor Commit (Dirty Reads); `rollback_stats()` ruft `resident_index.clear()` (löscht Cache der gesamten Collection!). | Konfigurierbares Byte-Budget mit LRU-Eviction + reale `memory_usage_bytes`-Zählung; Sichtbarkeit erst nach Commit; selektive Term-Invalidierung bei Rollback. |
| **R-02d** | **Hot-Path & Korrektheit:** `search_bm25` (`index_struct.rs:700-701`) macht 2× `RwLock::read()` + Clone; `encode_compact` (`posting_list.rs:219`) truncatet `u128`-DocIds; `compound_splitter.rs:234` prüft `min_component_len` nur auf Gesamtlänge. | Lock-/Clone-Steuer entfernen; `docid-128` sauber enkodieren; `min_component_len` auf Teilkomponenten prüfen + ≥ 500-Komposita-Golden-Test; `text_bench` sprachlich korrigieren. |

### 7.4 Graph-Engine (`contextra-graph`)

- **R-03a Zero-Copy-Snapshot-PPR (`ppr/snapshot.rs:95-133`):** `compute_ppr_at()` baut aktuell bei **jeder** PPR-Query einen neuen `GraphInner` inkl. `compact()` ($O(N + E \log E)$) auf. Umstellung auf Zero-Copy-Snapshot-View analog `path_rag/snapshot.rs:21-108`.
- **R-03b Echte Base + Delta-Architektur (`csr/inner/mod.rs:26-62, 176-182`):** Neben den 5 bereits auf `cow.rs` umgestellten Feldern liegen weiterhin **15 `Arc`-Collections** im RCU-Snapshot (`doc_to_edges`, `staged_*`, `hyperedges`, `tombstoned_edges`, etc.), sodass jede nächste Mutation per `Arc::make_mut` $O(N)$/$O(E)$ klont. Staging-State vom Reader-Snapshot trennen + leichtgewichtiges Delta-Overlay → amortisiert $O(1)$.
- **R-03c Release-Tests & Zero-Panic:** 3 rote Release-Tests in `049_stress__graph.log` fixen (2× `#[cfg(debug_assertions)]` in `csr/tests/basic_tests.rs`, Wanduhr-Speedup aus `ppr/tests/context_tests.rs:780` in Criterion-Bench verschieben); die 3 letzten `.expect()`-Stellen (`csr/inner/cow.rs:176,183,283`) entfernen.

### 7.5 Ranking, Fusion & Retrieval-Qualität (`contextra-rank`)

**Evidenz-Weckruf (`benchmarks/results/local_llm_contextra_bench.md`):**
- Ungewichtetes `rrf_fuse` verschlechterte R@1 gegenüber reinem HNSW (`nomic`: 87,5 % → 81,2 % R@1, 0,938 → 0,906 MRR; `qwen3`: 100,0 % → 87,5 % R@1, 1,000 → 0,938 MRR).
- Naives LLM-Contextual-Prefixing (`contextra-fast`) benötigte **63,86 s für 4 Chunks** und verschlechterte R@1 um **−25,0 pp** (100 % → 75 %).
- Das bisherige Eval-Set umfasste nur **8 Fragen auf ~13 % des Repos** (96/740 Dateien).

**Soll-Architektur:**
1. Gewichtetes RRF (`w_vec`, `w_text`, `w_graph`, `k_rrf` konfigurierbar) sowie Score-Normalisierung (Convex Combination / Min-Max).
2. Optionales lokales Cross-Encoder-Reranking (`contextra-infer-onnx` / `contextra-infer-ollama`) als First-Class-Option für LLM-Kontextqualität.
3. Verbindliches Retrieval-Qualitätsgate auf **≥ 50–100 repräsentativen Queries über 100 % Korpusabdeckung**: Hybride Suche muss den besten Einzel-Retriever bei R@5/MRR erreichen oder übertreffen.

### 7.6 MCP-Server, Inferenz-Adapter & Dogfooding (`contextra-mcp`, `contextra-infer-*`)

- **M-01 Tenant-Mismatch beheben:** `server_tools.rs:68,202` und `explain.rs:81` rufen `self.db.collection()` (unscoped) auf, während `tools_erase.rs:30` und `tools_crud.rs:120-125` mit `tenant_id` (`t:1:`) arbeiten → alle MCP-Tools auf denselben Tenant-Scope vereinheitlichen.
- **M-02 Tool-Korrektheit:** `contextra_upsert` (`server_tools.rs:101,216,289`) ruft `col.upsert()` statt `col.insert()` auf; `contextra_explain` (`explain.rs:86-95`) liefert echte Fusion-Provenance statt leerer `doc.metadata["provenance"]`.
- **M-03 Echte Embedding-/Rerank-Adapter:** `contextra-infer-ollama` (nach `futures`-Dep-Fix) und optional `contextra-infer-onnx` als optionale Adapter an `contextra-mcp` anschließen; `MockEmbeddingEngine` bleibt ausschließlich Test-Fallback.
- **M-04 Dogfooding über die echte Fassade:** `contextra-dev` nutzt `contextra` (Ring 4) statt Ring-0/1-Bypass, aktualisiert Dokumente atomar (kein Datenverlust bei Crash zwischen Delete und Manifest-Update), lädt persistierte `hnsw.idx`-Snapshots beim Start und indexiert 100 % des Zielkorpus.
- **ADR-010:** Kein HTTP-Transport im MCP-Server (reines Stdio).

---

## 8. Gates, CI, Benchmarks & Evidenz-Hygiene

### 8.1 Echte CI (`.github/workflows/ci.yml`)

Die bisherige einzige Workflow-Datei (`erasure-gates.yml`) prüfte keinen produktiven Crate-Build, keinen `cargo test`, kein `clippy`, kein `fmt` und kein `audit`. Neue verpflichtende CI-Pipeline:

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace --locked` (über `cargo nextest` wo verfügbar)
4. `cargo deny check` & `cargo audit` (0 Vulnerabilities, keine unmaintained/unsound Altlasten ohne befristete Begründung)
5. Architektur-Gate: `tests/arch` als Workspace-Mitglied prüft `capabilities.toml` gegen `cargo metadata` (Ring-Regeln + Unsafe-Inseln `sys`/`simd`) mit hartem Exit-Code ≠ 0.
6. Release-Feature-Grenze: kein `test-hooks` / `fault-injection` / `memory-only-storage` im Default-Release-Graph von `contextra`.
7. Nightly / Pre-Release Deep-Checks: Loom (`mvcc`, `store`), Miri (Parser & `sys`/`simd`-Fallbacks), Fuzz-Smoke (WAL, Manifest, Vector-v3).

### 8.2 Korrektur der Analyse- und Benchmark-Werkzeuge

- `tools/contextra_bench_all.py`:
  - `panic_surface()` schließt separate `#[cfg(test)]`-Dateien in `src/`, Kommentare/Doctests und `#[cfg(loom)]` korrekt aus.
  - `unsafe_count()` ignoriert String-Literale und Kommentare.
  - `summary.md` darf Miri/ASan-Status nur dann als geprüft ausweisen, wenn die entsprechenden Schritte tatsächlich ausgeführt wurden (`PASS`), nie bei Abbruch.
  - Build (`--no-run`) und Execution strikt trennen; `CARGO_BUILD_JOBS` am verfügbaren RAM deckeln.

### 8.3 Benchmark-Abnahmeziele (nur auf validiertem Medium)

Messungen gelten nur auf echtem Blockgerät (`ext4`/`xfs`, `Swap = 0`, `RLIMIT_MEMLOCK` ausreichend, ≥ 8 Kerne für Contention, Median-CV < 15 %, ohne thermisches Throttling):

| Bereich | Zielmetrik | Aktueller Ist-Stand (01.12.2026) |
| --- | --- | --- |
| **Store vs. `redb`** | `sequential_write` ≤ 1,5× · `mixed` ≤ 2,0× · `random_read` ≤ 1,0× · `range_scan` ≤ 1,5× | `1,26×` / `1,68×` / `0,81×` / **`3,15×` (✖)** |
| **Vector / SIMD** | `vector_trusted` ≤ 1,2× `simd_auto` · `compute_distance` (untrusted) ≤ 1,2× | `0,89×–0,97×` (✔) / **`1,55×` (✖)** |
| **Graph** | `5k/15k` zu `1k/3k` ≤ 6× · `100k` Scale ≤ 4 GiB RSS · Snapshot-PPR Zero-Copy | `O(N+E)` Deep-Clone / PPR-Rebuild (✖) |
| **Text** | Insert amortisiert $O(1)$ je Posting · RAM unter Budget · 0 Lock/Clone-Steuer | $O(N^2)$-Rewrite, unbegrenzter RAM (✖) |
| **LLM-RAG End-to-End** | ≥ 50–100 Queries, 100 % Korpus · Hybrid ≥ bestes Einzelsignal · p50 < 10 ms | 8 Queries, 13 % Korpus, Hybrid −6,3…−12,5 pp (✖) |

---

## 9. Konsolidierter Arbeitsplan (`R0`–`R4`, 1 Arbeitspaket = 1 PR)

Ersetzt alle bisherigen kollidierenden Nummerierungen (`WP-0..16`, `WP-1..12`, `E0..E10/S1..S16/V1..V8`, `WP-P0-1..4`).

### Phase R0 — Blocker weg, CI grün, CVEs eliminiert

- **R0.1 Build & CI entblocken:** `vector` `diskann` `E0308` (`vector_index_impl.rs:184`) + 2 Mmap-Tests + `mmap`-Feature-Kopplung; `graph` 3 Release-Tests; `cargo fmt --all`; `clippy` in `crypto` (34) + `testkit` (5); `testkit/invariant_coverage.rs` bereinigen; `.github/workflows/ci.yml` anlegen; `[profile.release]` auf `lto = "thin"` + Test-Binary-Konsolidierung.
- **R0.2 Krypto-, Supply-Chain- & License-Rückbau (`D-27`..`D-33`):** Tote `contextra-crypto`-Module (~4,35k LOC) inkl. `ed25519-dalek` (**`RUSTSEC-2026-0620` weg**) & `lru` (**`RUSTSEC-2026-0253` weg**) entfernen; `contextra-durable-fs`, `sys/{vault,mlock}`, `LicenseGate`/`OpenFastGate`-Bug entfernen; `bincode`/`fxhash`/`flatbuffers`/`tokio=["full"]`/`deny.toml` bereinigen.
- **R0.3 Store-Testsuite 100 % grün & Tooling-Fix:** Alle 17+1 roten Store-Tests fixen (inkl. `S-01` `memtable::shard_for`); `tools/contextra_bench_all.py` Falsch-Positiv-Bugs beheben; `tests/arch` als Workspace-Mitglied verdrahten.

### Phase R1 — Korrektheit & Wurzelbugs

- **R1.1 Plattform & OS-Primitiven:** Echter `DirLock` (`File::try_lock`), einheitliches `write_atomic`/`sync_dir` in `contextra-sys`, `DirSyncUnavailable` (Windows Tier 2).
- **R1.2 Store Concurrency & Durability:** `LeaderCancelGuard`-Livelock (`S-03`), Lock-Ordnung (`lock_order.rs` ↔ `compaction.rs`/`write.rs`) + Debug-Checker, `wal/flusher.rs` Poison-Drain, `DurabilityMode` (`S-04`, CRC-32 Default), `ContextraError` ≤ 24 B (`R-6`), typsicheres `Poisoned`.
- **R1.3 Text, Engine & MCP Korrektheit:** `wand.rs:295` `'0'`-Prefix-Bug (`R-02a`), `docid-128`-Truncation, `compound_splitter` `min_component_len`, `supersedes` Snapshot-Isolation (`R-01c`), Multi-Anchor-Drop, TOCTOU-Pin, `AUTO_EXTRACTION_REGISTRY` in `Collection`, `relate_bidirectional`/`relate_n_ary`, `auto-extraction-opt-out`-Forwarding, MCP Tenant-Mismatch + `contextra_upsert` (`M-01`, `M-02`).
- **R1.4 Erasure-Entschlackung (`D-34`):** Hot-Path-Steuer (`index_struct.rs:700`, 8-MiB-Boot-Journal) entfernen und auf pragmatisches Löschmodell (§5: Tombstone + synchrones `drop_collection` + `compact`) umbauen.

### Phase R2 — Performance- & Ressourcen-Hebel

- **R2.1 `contextra-engine` Hybrid-Hot-Path:** Vector ∥ Text parallel (`R-01a`), 1× Hydration nach RRF (`R-01b`), `RoaringBitmap`-Metadatenfilter (`R-01d`).
- **R2.2 `contextra-ports` & `contextra-store` Zero-Copy:** `(Bytes, Bytes)`-Scan mit Pushdown-Limit + Accumulator-Guard + SSI-Prefix-Tracking (`S-05`, Ziel `range_scan` ≤ 1,5× `redb`), 4–5× Commit-Clones reduzieren.
- **R2.3 `contextra-text` Skalierung:** Delta-/Segment-Posting-Updates statt $O(N^2)$ (`R-02b`), LRU-Byte-Budget für `ResidentPostingIndex`, Commit-Sichtbarkeit & selektives Rollback (`R-02c`).
- **R2.4 `contextra-graph` Skalierung:** Zero-Copy-Snapshot-PPR (`R-03a`), Base+Delta für alle 15 `Arc`-Collections (`R-03b`), 3 letzte `.expect()` entfernen (`R-1`), ~4,9k LOC Ballast entfernen (`D-33`).
- **R2.5 `contextra-vector` & `contextra-simd`:** HNSW-Read-Path lock-/allokationsarm, integrierte SIMD-NaN/Inf-Prüfung (untrusted ≤ 1,2×), totes `RaBitQ` entfernen, 8-Kern-Contention-Messung (`D-35`).

### Phase R3 — Architektur-Konsolidierung & LLM-RAG-Reife

- **R3.1 Crate-Bereinigung:** `contextra-db` auflösen (`D-28`), `contextra-rank` um ~2,3k LOC verschlanken + gewichtetes RRF / Score-Normalisierung (§7.5), `contextra-checkpoint` Restore-Vertrag (§6.2 `S-07`), `contextra-ingest` auslagern (`D-32`).
- **R3.2 Echte lokale LLM-Pipeline & Dogfooding:** `contextra-infer-ollama` / `contextra-infer-onnx` in Workspace & `contextra-mcp` verdrahten (`M-03`), `contextra-dev` über echte `contextra`-Fassade (`M-04`), ≥ 50–100-Query-Retrieval-Benchmark über 100 % Korpus (§7.5).

### Phase R4 — Validierter Gesamtnachweis

- Vollständiger, nicht abgebrochener Benchmark- und Deep-Check-Lauf (Loom, Miri, Fuzz) auf sauberem Zielhost (Swap = 0, ext4/xfs, ≥ 8 Kerne, 0 FAIL, 0 ABGEBROCHEN, alle §8.3-Ziele grün).

---

## 10. Arbeitsanweisungen für Agenten

1. **Toolchain:** `rust-toolchain.toml` pinnt `1.89.0` (über conda-forge/micromamba installierbar; lokal als Fallback `RUSTUP_TOOLCHAIN=stable`).
2. **Arbeitsdisziplin:** Ein Arbeitspaket aus §9 pro PR; bei Bugfixes zuerst roten Reproduktionstest schreiben; kein stillschweigendes Überschreiben der Spezifikation — Abweichungen gehören als Erratum in Anhang A.
3. **Definition of Done (je PR):**
   - `cargo fmt --all --check` grün.
   - `cargo clippy -p <crate> --all-targets -- -D warnings` (bzw. `--workspace`) grün.
   - `cargo test -p <crate> --locked` (bzw. `--workspace`) grün, keine neuen `#[ignore]`.
   - `cargo deny check` & `cargo audit` grün.
   - Bei Kanten- oder Reifegradänderung: `capabilities.toml`, §3.1 und Anhang A synchronisiert.
   - Ehrlicher Bericht im PR: ausgeführte vs. nicht ausgeführte Prüfungen, exakte Messumgebung bei Benchmarks.

---

## Anhang A – Entscheidungsregister und Errata (Stand MSA v3.0)

### A.1 Neue und aktualisierte Entscheidungen (`D-27` bis `D-36`)

| ID | Entscheidung | Beleg / Auswirkung |
| --- | --- | --- |
| **D-27** | `contextra-durable-fs` entfernen; OS-Primitiven (`DirLock` via `File::try_lock`, `write_atomic`, `sync_dir`, `PlatformCaps`) in `contextra-sys` konsolidieren. | 0 Workspace-Abhängige; löst 3-fach-Duplizierung und fehlendes OS-Locking (`PLAT-F04`). |
| **D-28** | `contextra-db` auflösen; `contextra` und `contextra-bench` binden direkt `contextra-engine`. | `db/src/lib.rs` hat 740/863 Testzeilen + 123 Re-Export-Zeilen; übrige 4 Module sind tot/defekt. |
| **D-29** | `contextra-crypto` um ~4.350 LOC (~67 %) toten Legacy-Code verschlanken; `ed25519-dalek`, `lru`, `argon2`, `regex`, `bincode`, `serde_json`, `blake3` entfernen. | Eliminiert `RUSTSEC-2026-0620` (`curve25519-dalek`) und `RUSTSEC-2026-0253` (`lru`) an der Wurzel. |
| **D-30** | Ungenutzte `contextra-sys/src/{vault.rs, mlock.rs}` (603 LOC) und `contextra-db/src/volatile_vault.rs` entfernen. | 0 Produktionsaufrufer; behebt `munlock`-Alignment-Risiko. |
| **D-31** | `LicenseGate` / `FeatureRing::Sovereign` / `PerformanceProfile::Compliance`-Plumbing entfernen; ehrliche `DurabilityMode`-Konfiguration (`FullSync` CRC-32 Default, `Buffered`, `MemoryOnly`). | Behebt `ContextraBuilder::build()`-Fehler bei `Compliance` (`builder.rs:374-377`) und `WalNoHmac`/`MemoryOnly`-HMAC-Steuer (`write.rs:508,545`). |
| **D-32** | `contextra-infer-ollama` (+ optional `contextra-infer-onnx`) als echte RAG-Adapter integrieren; `contextra-ingest` (21k LOC, 12 fehlende Parser-Deps) aus Kern-Repo auslagern. | Entblockt echte lokale LLM-Embeddings/Reranking ohne 12 schwere Parser-Supply-Chain-Risiken. |
| **D-33** | Tote Ring-0-Module in `rank` (~2,3k LOC), `graph` (~4,9k LOC) und `vector::quantize_rabitq` (525 LOC) entfernen; `experimental-diskann` sauber als experimentell trennen. | Reduziert Wartungs-, Compile- und Audit-Fläche drastisch. |
| **D-34** | Behörden-Erasure-Apparat (~10,9k LOC) durch pragmatisches Löschmodell (§5: Tombstone + synchrones `drop_collection` + `compact`) ablösen. | Beseitigt 8-MiB-Boot-Journal, ungenutzte Background-Tasks und BM25-Hot-Path-Lock/Clone (`index_struct.rs:700`). |
| **D-35** | RAG-Hot-Path-Optimierung (§7): Vector ∥ Text, 1× Hydration nach RRF, `RoaringBitmap`-Filter, `Bytes`-Scan, Delta-Postings + LRU-Budget, Zero-Copy-PPR + Base+Delta, gewichtetes RRF; HNSW-RCU erst nach ≥ 8-Kern-Nachweis. | Adressiert alle gemessenen Latenzen, Allokationen, $O(N^2)$-Pfade und den Hybrid-Recall-Abfall. |
| **D-36** | Echte CI (`.github/workflows/ci.yml`), `lto = "thin"` Default, Test-Binary-Konsolidierung, `bincode`/`fxhash`/`flatbuffers` raus, `ContextraError` ≤ 24 B, Scanner-Fix in `contextra_bench_all.py`. | Behebt 3600s-Build-Timeouts, Supply-Chain-Gates und Falsch-Positiv-Metriken. |

### A.2 Abgelöste v2.0-Entscheidungen und Errata (`SUPERSEDED`)

| v2.0-ID | Status in MSA v3.0 | Begründung |
| --- | --- | --- |
| **ADR A–G, D-01 (`Regulated`), D-16, D-19, D-23, D-24, D-25, E-32, E-34…E-42** | **SUPERSEDED durch `D-34`** | Hochsicherheits-Löschkette für Soloentwickler-RAG nicht zielführend; am HEAD ohnehin unverdrahtet (`LayerRegistry` leer). |
| **D-05 (`Compliance`/`mlock`)** | **SUPERSEDED durch `D-30`, `D-31`** | `mlock(FailClosed)` und `FeatureRing::Sovereign` entfernt (Miri-Regel für `sys`/`simd` bleibt bestehen). |
| **D-06** | **PRÄZISIERT durch `D-34`** | Namenswiederverwendung nach synchronem Abschluss von `drop_collection`, ohne Erasure-Saga. |
| **D-12, E-04** | **PRÄZISIERT durch `D-27`** | `durable-fs` entfällt; statt 3-fach-Duplizierung zentrale kleine OS-Primitiven in `contextra-sys`. |
| **D-15, V-D5** | **PRÄZISIERT durch `D-35`** | HNSW-RCU nicht mehr bedingungslose Pflicht; `wp14b` belegte fehlenden Contention-Nachweis auf 2 vCPU. |
| **D-17, E-38** | **PRÄZISIERT durch `D-28`** | Facade-Invariante gilt für `contextra` nach direkter Anbindung an `contextra-engine`. |
| **D-26, E-DOC-12** | **ABGESCHLOSSEN** | Option B (`commit_mutex` über `fsync`) mit WP-2B Stufe 1 (`next_wal_seq`) akzeptiert; Test `commit_tests.rs:391` bereinigen; kein `CommitOrderGate` ohne Multi-Writer-Engpass-Beleg. |
| **E-01…E-31, E-DOC-01…11** | **BEREINIGT / INTEGRIERT** | Tote Verweise (`docs/erasure/00–14`, `governance/`, `SPEC §7.7`, `docs/README.md`) entfernt; gültige Punkte in §3, §4, §8, §9 überführt. |
| **E-FSYNC-1** | **INTEGRIERT in §4 R-4** | `INV-FSYNC-1` (irreversibles Handle-Poisoning nach `fsync`-Fehler) normativ in R-4 verankert. |

---

## Anhang B – Wesentliche Änderungen gegenüber MSA v2.0 (Rev. 4)

1. **Strategischer Pivot:** Fokus auf latenzarmes, ressourcenschonendes hybrides RAG für LLMs statt Behörden-Löschkette; klare Soloentwickler-Scope-Grenze (§1, §5).
2. **Aufdeckung von Falsch-Positiven:** „2.533 Panics“ waren zu 99,88 % `#[cfg(test)]`/Kommentare/Loom (real **3** Stellen in `cow.rs`); „`store=1 unsafe`“ war das String-Literal `"unsafe path"` in `pending.rs:151` (real **0**).
3. **Aufdeckung versteckter Wurzelbugs:** `memtable::shard_for` Tenant-Kollision auf Shard 7 (`S-01`), `wand.rs:295` `'0'`-Prefix-Bug (`R-02a`), $O(N^2)$-Text-Insert (`R-02b`), sequentielle Hybrid-Suche + 3× Hydration + `u64::MAX`-Snapshot-Bruch (`R-01`), Full-Collection-Scan bei Filtern (`R-01d`), Snapshot-PPR-Rebuild (`R-03a`), 15 `Arc`-Deep-Clones in `graph` (`R-03b`), MCP-Tenant-Mismatch (`M-01`), `Compliance`-Builder-Bug (`D-31`), `WalNoHmac`/`MemoryOnly`-HMAC-Steuer (`S-04`), DiskANN-Heap-Load ohne `mmap`-Feature (§7.2).
4. **Radikaler Rückbau:** Entfernung von `durable-fs`, `contextra-db`, ~67 % von `contextra-crypto` (inkl. `RUSTSEC-2026-0620` & `RUSTSEC-2026-0253`), `LicenseGate`, `sys/{vault,mlock}`, `ingest` (Auslagerung) sowie ~7,7k LOC toter Ring-0-RAG-Module (§3.2).
5. **Einheitlicher Arbeitsplan & echte CI:** Konsolidierung von 4 kollidierenden WP-Systemen auf `R0–R4` (§9) und Ablösung der reinen Erasure-CI durch vollständige Workspace-CI (§8.1).
