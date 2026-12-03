# Contextra – Master-Spezifikation (MSA v3.2 – Final)

*Stand 02.12.2026 · Basis: `main` HEAD `7e17f1b58` (inkl. Erratum `E-34` zur Löschkette) + Erratum `E-43` (Performance-Härtung, HEAD `ffd75a6b0`, `D-38`…`D-45`) · Ersetzt MSA v3.0 & v3.1 · Status: normativ & endgültig entschieden*

> **Verifikationsgrenze.** Vollständige statische Prüfung der Codebasis (alle 22 Crates, `Cargo.toml`, `Cargo.lock`, `capabilities.toml`, `deny.toml`, `clippy.toml`, `tools/`, `.github/workflows/`) sowie Auswertung aller protokollierten Evidenz- und Benchmark-Artefakte (`evidence/bench-20261201T030735Z-868a64362/`, `evidence/2026-12-01-store-commit-durchsatz/`, `evidence/2026-12-01-wp14-distance-validation/`, `evidence/2026-12-01-wp14b-contention-baseline/`, `benchmarks/results/local_llm_contextra_bench.md`). Für Erratum `E-34` am `HEAD 7e17f1b58` wurden zusätzlich `python3 tools/erasure_gates.py` (605 Dateien, 0 Verstöße, 28 Altlasten) sowie gezielte `cargo test`-Läufe ausgeführt: `contextra-store --lib erasure::` (14/14 PASS), `contextra-store --test core erasure_` (12/12 PASS), `contextra-engine --lib erasure::` (1/1 PASS), `contextra-engine --test tx_recovery_and_erasure` (6/6 PASS) und `contextra --test deletion_e2e` (2/3, mit reproduziertem 60s-Timeout `K-51` in `test_tdel_1_canary_bytes_erased_after_erase_purged`). Es gibt in diesem Dokument **keine offenen Architekturfragen und keine „Entweder-oder“-Optionen** mehr; jede Designentscheidung ist bis auf Datenstruktur-, Protokoll- und Signatur-Ebene festgelegt.

---

## 0. Lesekarte

Ein Coding-Agent liest vor jeder Änderung **§1–§4 und §10** sowie **genau** den Abschnitt seines Arbeitspakets (§5–§9) und die dort genannten Codedateien.

| Thema | Abschnitt | Maßgebliche Referenz / Evidenz |
| --- | --- | --- |
| Pflichtlektüre für jedes Arbeitspaket | §1–§4, §10 | `AGENTS.md`, `CLAUDE.md` |
| Reihenfolge der Umsetzung (`R0`–`R4`) | §9 | `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` |
| Lösch- & Collection-Lebenszyklus | §5 | `D-34` in `docs/ENTSCHEIDUNGEN.md` |
| Store, WAL v4, MemTable, Lock-Ordnung, Ports, Checkpoint | §6 | `evidence/2026-12-01-store-commit-durchsatz/README.md` |
| Hybrid-Suche, Mandanten-Keyspace, Vector, SIMD, Text, Graph, Rank, MCP | §7 | `evidence/2026-12-01-wp14-distance-validation/`, `benchmarks/results/local_llm_contextra_bench.md` |
| CI, Supply Chain (`deny.toml`), Profile, Benchmarks, Scanner | §8 | `evidence/bench-20261201T030735Z-868a64362/summary.md` |
| Entscheidungsregister & abgelöste Alt-Entscheidungen | Anhang A, B | `docs/ENTSCHEIDUNGEN.md` (Rev. 7) |

**Entfernte tote Verweise.** Nicht existente Dateien aus älteren Spezifikationen (`docs/erasure/00–14`, `KONZEPT-LOESCHKETTE-FUNDAMENT.md`, `docs/README.md`, `docs/REDUCTION_SPEC.md`, `governance/*`, `PLAN.md`, `VETOES.md`, `SPEC §7.7`) sind ersatzlos gestrichen. Große generierte Berichte (`docs/CONTEXTRA_INTERFACE_SPECIFICATION_20261130.md` 806 KB, `docs/crate-coupling-report.md` 191 KB) nie vollständig laden.

---

## 1. Produktauftrag und messbare Ziele

**Auftrag.** Contextra ist eine eingebettete, latenzarme, ressourcenschonende hybride Speicher- und Abrufmaschine (HNSW-Vektorsuche + BM25/WAND-Volltext + optionaler CSR-Graph + gewichtete RRF-Fusion) zur präzisen Kontext-Versorgung lokaler und externer LLMs — als Rust-Bibliothek (`contextra`) und als lokaler Stdio-MCP-Server (`contextra-mcp`).

**Verbindliche Abgrenzung (Soloentwickler-Fokus).** Contextra ist **kein** Behörden- oder Geheimdienst-Compliance-System. Folgende Subsysteme entfallen vollständig: Ed25519-Löschzertifikate (`DeletionProof`), `AuditChain`, `kv_shredding`, `StoreLedger`/`LedgerSink`, `ErasureProfile::Regulated`, `CheckpointTaintPolicy`, `MediaScrub` (`contextra-durable-fs`), `LicenseGate` / `FeatureRing::Sovereign`, `mlock(FailClosed)`-Tresore sowie doppelte/veraltete `Purger`-Implementierungen. Der bereits weit umgesetzte, ressourcenschonende Storage-/Engine-Löschkern (`StoreErasureKernel`, `StoreGate`/`ReadGate`, `Journal`, `PendingDelete`, `ErasureRuntime`/`erasure_worker`, `ErasureLayer`) **bleibt im Projekt** und wird fertig verdrahtet (`D-34` Rev. 6).

**Messbare Produktziele (in strikter Prioritätsreihenfolge):**

1. **(P1) Retrieval-Qualität & niedrige Latenz für LLMs:** Hybride Suche erreicht oder schlägt den besten Einzel-Retriever (R@1, R@5, MRR auf ≥ 50–100 Queries über 100 % Korpus); parallele Ausführung `Vector ∥ Text`; exakt **1× Hydration nach RRF**; p50-Hybrid-Query < 10 ms auf lokalen Workloads (exkl. Embedding-Inferenz); produktive Anbindung lokaler Modelle (`contextra-infer-ollama`, `contextra-infer-onnx`).
2. **(P2) Ressourcenschonung:** Kalkulierbarer RAM-Bedarf — SIEVE-begrenzter Posting-Cache (Default 64 MiB/Collection) in `contextra-text`, echtes `mmap` + SQ8 in `contextra-vector`, Zero-Copy-Snapshot-PPR und Base+Delta-CSR in `contextra-graph`, kein 8-MiB-Erasure-Boot-Journal beim Start (lazy Anlage bzw. Default-Reserve ≤ 64 KiB; `erasure_worker` rein `Notify`-getrieben mit 0 Idle-CPU und ~1 ns `AtomicBool`-Fast-Path bei Inaktivität), keine ungenutzten Hintergrund-Worker, `size_of::<ContextraError>() <= 24`.
3. **(P3) Crash-Sicherheit & saubere Nebenläufigkeit:** Kein Verlust bestätigter Commits (WAL + Manifest v2 + `fsync` + echter OS-`DirLock` via `File::try_lock`); strikte Snapshot-Isolation über `last_applied_seq` (nie `u64::MAX` in Lese-/Filterpfaden); widerspruchsfreie Lock-Hierarchie; cancel-sicherer Group-Commit.
4. **(P4) Ehrliche, atomare Löschung:** `delete(doc_id)` = leichtgewichtiges Retire (atomare Tombstones in LSM/Indizes + HNSW-`zeroize`); `erase(target, opts)` = crash-sichere Löschkette mit sofortigem ReadGate (**G1**) und physischer Bereinigung aller aktiven Contextra-Dateien (MemTable, SSTable-1:1-Rewrite, WAL-Schnitt, Text/HNSW/Graph-Indizes — **G3**); `drop_collection(name)` = über `drop_collection_with_erasure` (Namenswiederverwendung erst nach `Completed`, `D-06`); `compact()` = expliziter physischer GC. Garantiegrenze (`AGENTS.md` Regel 8): Anwendungs- und Dateisystemebene; keine Aussagen über OS-Swap, Core-Dumps, SSD-Wear-Leveling, CoW-Snapshots oder externe Backups/Checkpoints.
5. **(P5) Produktionsreife & Wartbarkeit:** **0** produktive Panics (aktuell real **3** `.expect()` in `crates/contextra-graph/src/csr/inner/cow.rs:176,183,283`), `unsafe` ausschließlich in `contextra-sys` und `contextra-simd` (aktuell real **0** in `store`), **0** Advisory-Ausnahmen in `deny.toml`, grüne Workspace-CI.

---

## 2. Quellen und Rangfolge

Bei Widerspruch gewinnt strikt die niedrigere Rangzahl:

1. **`docs/SPEC.md` (MSA v3.2)** — alleinige normative Spezifikation.
2. **`docs/ENTSCHEIDUNGEN.md` (Rev. 7)** — verbindliches Entscheidungsregister (`D-01`…`D-45`), synchron mit MSA v3.2 inkl. Erratum `E-43`.
3. **`capabilities.toml`** — Ring, Klasse und erlaubte interne Abhängigkeiten (wird in Phase R0/R3 exakt auf §3.1 gezogen).
4. **Code am HEAD mit grünen Tests** — Ist-Zustand; Abweichungen zu Rang 1 sind über §9 abzuarbeiten.
5. **Informative / historische Dokumente** — `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (Evidenz-Grundlage), `docs/contextra-quelle-der-wahrheit.md`, `docs/contextra-stabilisierung-implementierungsspezifikation.md`, `docs/contextra-loeschkette-spezifikation-ist-stand.md`, `docs/contextra-dogfooding-implementierungsspezifikation.md`, `docs/CONTEXTRA_PLATFORM_COMPAT_SPEC.md`, `docs/implement/*`, generierte Berichte. **Keines dieser Dokumente überstimmt Rang 1.**

---

## 3. Ziel-Architektur, Crate-Zuschnitt & Rückbau

### 3.1 Verbindliche Ziel-Crate-Karte (21 Workspace-Crates: 18 Lib/Server + 3 Tooling)

Ring 0 ist strikt frei von `tokio`. `[dev-dependencies]` dürfen zusätzlich `contextra-testkit` und niedrigere Ringe nutzen, niemals höhere.

| Crate | Ring/Klasse | Zweck (Soll) | Erlaubte interne `[dependencies]` | Unsafe |
| --- | --- | --- | --- | --- |
| `contextra-types` | 0/B | Grundtypen (`DocId`, `TxId`, `TenantId`, `DurabilityMode`, `ErasureId`/`EraseTarget`/`ErasureState`, `ContextraError` ≤ 24 B) | – | verboten |
| `contextra-ports` | 0/B | Traits (`Clock`, `Rng`, `Vfs`, `StorageEngine` mit `(Bytes, Bytes)`-Scans, `EmbeddingProvider`, `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner`) | `types` | verboten |
| `contextra-sync` | 0/A | Einheitliche Sync-Fassade (`parking_lot` / `cfg(contextra_loom)`, genutzt in `mvcc`; *Erratum `E-44`*) | – | verboten |
| `contextra-mvcc` | 0/B | Snapshot-Isolation, SSI inkl. `ReadSet::record_prefix`, Snapshot-Pins | `ports`, `sync`, `types` | verboten |
| `contextra-sys` | 0/A | OS-Primitiven: `mmap`, `DirLock` (`File::try_lock`), `write_atomic`, `sync_dir`, `PlatformCaps` | – | **Insel** |
| `contextra-simd` | 0/A | AVX2/AVX-512/NEON Distanz-Kernels inkl. integrierter NaN/Inf-Prüfung | `types` (optional) | **Insel** |
| `contextra-crypto` | 0/A | Schlankes At-Rest-Crypto (~830 LOC): `KeyManager` (AES-256-GCM-SIV), `WalHmac` (nur MFW3), `hkdf_expand`/`ledger_mac` (~30 LOC für `StoreErasureKernel`) | `ports`, `types` | verboten |
| `contextra-vector` | 0/A | `HnswIndex`, SQ8-Quantisierung, echtes `mmap`, ACORN-Pre-Filtering | `mvcc`, `ports`, `simd`, `sys`, `types` | verboten |
| `contextra-text` | 0/A | BM25/WAND, `GermanMorphTokenizer`/`compound_splitter`, Delta-Postings, SIEVE-Cache | `ports`, `types` | verboten |
| `contextra-graph` | 0/A | CSR (`CsrBase` + `GraphDelta` + `GraphWriterState`), Zero-Copy-Snapshot-PPR, Hyperedges | `ports`, `types` | verboten |
| `contextra-rank` | 0/A | Gewichtetes RRF, Score-Normalisierung, `ProvenanceRecord` | `ports`, `types` | verboten |
| `contextra-store` | 1/B | LSM, WAL (`MFW4` CRC-32 Default, `MFW3` Encrypted), Manifest v2, SIEVE-Block-Cache, `StoreErasureKernel` (`StoreGate`, `Journal`, `PendingDelete`, `purge_lsm`) | `crypto`, `mvcc`, `ports`, `sync`, `sys`, `types` | verboten |
| `contextra-checkpoint` | 1/B | Konsistentes LSM-Backup + Restore mit deterministischem Index-Rebuild-Vertrag | `ports`, `types` | verboten |
| `contextra-infer-ollama` | 2/A | Optionaler lokaler Ollama-Adapter (Embeddings, Cross-Encoder/Reranking) | `ports`, `types` | verboten |
| `contextra-infer-onnx` | 2/A | Optionaler In-Process-ONNX-Adapter (`default = []`; `ort` mit `load-dynamic` statt `download-binaries`) | `ports`, `types` | verboten |
| `contextra-engine` | 3/C | Collections, einheitlicher Tenant-Keyspace, parallele Hybrid-Suche, `RoaringBitmap`-Filter | `checkpoint`, `graph`, `mvcc`, `ports`, `rank`, `store`, `text`, `types`, `vector` | verboten |
| `contextra` | 4/C | Öffentliche Fassade, Builder & interner UTF-8/Markdown/Code-Chunker (≤ 300 LOC) | `engine`, `ports`, `types` | verboten |
| `contextra-mcp` | 4/C | Stdio-MCP-Server (ADR-010: kein HTTP), optionale Features `ollama`, `onnx` | `contextra`, `infer-ollama` (opt), `infer-onnx` (opt), `ports`, `rank`, `types` | verboten |
| `contextra-testkit` | Tooling/T | Mocks, `CrashVfs`, `FaultVfs`, Referenzmodell | `ports`, `types` | verboten |
| `contextra-bench` | Tooling/T | Mikro-, `redb`-Vergleichs- und End-to-End-RAG-Benchmarks | `contextra`, `engine`, `ports`, `rank`, `store`, `text`, `types`, `vector` | verboten |
| `tests/arch` | Tooling/T | Automatisiertes Architektur- & Unsafe-Insel-Gate gegen `capabilities.toml` | – (extern: `toml`, `serde`) | verboten |

*(Hinweis: 18 Bibliotheks-/Server-Crates + 3 Tooling-Crates = 21 `members` in Root-`Cargo.toml`; `default-members` schließt `contextra-bench`, `contextra-infer-ollama` und `contextra-infer-onnx` aus schnellen Offline-Default-Läufen aus, CI baut `--workspace`.)*

### 3.2 Endgültige Rückbau-Liste (`git rm` / Code-Entfernung)

1. **Komplette Crates entfernen (`git rm -r`):**
   - `crates/contextra-durable-fs/` (3.174 LOC inkl. Tests, 0 Abhängige — `D-27`).
   - `crates/contextra-db/` (2.089 LOC, reiner Re-Export-Shim + tote Module `homeostat`, `pid_latency_controller`, `multistep`, `volatile_vault`; erhaltenswerte Integrationstests nach `crates/contextra/tests/` verschieben — `D-28`).
   - `crates/contextra-ingest/` (21.039 LOC, kompiliert nicht, 12 fehlende schwere Parser-Deps `lopdf`/`cfb`/`html5ever`/`calamine`/`mail-parser` — `D-32`; stattdessen schlanker UTF-8/Markdown/Code-Chunker ≤ 300 LOC direkt in `contextra`).
2. **Unverdrahteten Compliance-/Scrub-Mantel und Alt-Purger entfernen (`D-34` Rev. 6):**
   - **Entfernt werden:** `FlushPurgeFence` (`store/src/lsm/fence.rs`, `enter_purge` hat 0 Aufrufer), `StoreLedger` (`store/src/erasure/ledger.rs`) & `ports/src/ledger.rs`, altes Scanner-Duplikat `crates/contextra-store/src/scanner/`, `crates/contextra-text/src/inverted/purge.rs` (`TextPurger`, `#[deprecated]`), `crates/contextra-vector/src/compat/purge.rs` (`HnswPurger`), `crates/contextra-graph/src/purger.rs` (`GraphPurger`), `ErasureProfile::Regulated`, `CheckpointTaintPolicy`, `ErasureStatus.ledger_index`, `ContextraConfig::deletion_proof_active`, sowie der `BLOCKED`-Scheintest `test_tdel_3_proof_verification_fails_with_invalid_key` in `crates/contextra/tests/deletion_e2e.rs`.
   - **Behalten & fertig verdrahtet:** `store/src/erasure/{mod,journal,gate,filter,pending,purge_lsm}.rs`, `engine/src/erasure/*`, `engine/src/background_workers/erasure_worker.rs`, `ports/src/{erasure,gate}.rs`, `types/src/erasure.rs` (entschlackt), `text/src/{erasure.rs, inverted/scanner.rs}`, `vector/src/compat/{erasure.rs, scanner.rs}` + `hnsw/deletion.rs`, `mcp/src/tools_erase.rs`, `testkit/src/{erasure_model,erasure_mocks,conformance/erasure_layer}.rs` + `tools/erasure_gates.py`.
3. **Tote Krypto-, Lizenz- und Tresor-Module entfernen (`D-29`, `D-30`, `D-31`):**
   - In `contextra-crypto`: `deletion_proof/`, `kv_shredding.rs`, `revocation_log.rs`, `audit_chain.rs`, `ed25519_proof.rs`, `aead.rs`, `dek.rs`, `secret.rs`, `erasure_root.rs`, `anti_tamper::Blake3Chain`, `wal_crypto::{KmsProvider, LocalKeyManagerKms, EncryptedWal, CloudEgressGuard}`, `kdf::{KdfParams, KdfHeader, derive_key_argon2id}` sowie `default = ["legacy-erasure", "test-utils"]`. Es bleiben ausschließlich `KeyManager`, `WalHmac` (MFW3) sowie `hkdf_expand`/`ledger_mac` (~30 LOC für `StoreErasureKernel`).
   - In `contextra-sys`: `vault.rs` und `mlock.rs` (603 LOC, 0 Aufrufer).
   - In `contextra-ports` / `contextra` / `contextra-engine` / `contextra-mcp`: `ports/src/license.rs`, `ports/src/plugin.rs` (0 produktive Plugins; `plugin_registry` in `McpServer` immer `None`), `PerformanceProfile`, `CollectionProfile`/`DeploymentTier`, `OpenFastGate`.
4. **Tote Index- und Ranking-Module entfernen (`D-33`):**
   - In `contextra-vector`: `quantize_rabitq.rs` (525 LOC, tot) **und** `diskann/` (~4.200 LOC, unverdrahtet, No-op-Transaktionen `last_tx_id = 0`, $O(N \cdot P)$ Inserts, `E0308`-Buildbruch). 100 % Fokus auf `HnswIndex` + SQ8 + `mmap` + ACORN.
   - In `contextra-graph` (~4.900 LOC): `apprh/`, `session_dag.rs`, `tl_hfd/`, `consistency_enforcement.rs`, `edge_reinforcement.rs`, `edge_reinforcement_buffer.rs`, `entity_extraction.rs`, `provider.rs`, `provenance.rs`, `hyperedge_suggest.rs`, `ppr_stream.rs`.
   - In `contextra-rank` (~2.275 LOC): `dibud/`, `explain.rs`, `metrics.rs`, `fusion/global.rs`, `calibration/conformal.rs`, `calibration/platt.rs`, `drift.rs`, `local_types.rs`.
   - In `contextra-store`: `LruCacheBackend` und `block-cache-v2`/`quick_cache` in `sstable/block_cache.rs` (`SieveCacheBackend` ist alleiniger Standard); `store/src/sync.rs` (nutzt `contextra-sync`).
5. **Workspace-Konfigurationsreste entfernen:** `contextra-index`-Alias & `flatbuffers` in `Cargo.toml`, `.cargo/config.toml` (`xtask`), `governance/`-Verweise in `clippy.toml`, Root-Dateien `tests/layering.rs` & `tests/unsafe_islands.rs`, ungenutzte Deps `memmap2`/`uuid` in `store/Cargo.toml`, doppeltes `serde_json` in `checkpoint/Cargo.toml`.

---

## 4. Verbindliche Engineering-Regeln (R-1 bis R-9)

- **R-1 Zero-Panic & Lints.** Alle Workspace-Lints (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock` = `deny`) bleiben aktiv. Die letzten **3** realen Produktions-`.expect()` (`crates/contextra-graph/src/csr/inner/cow.rs:176,183,283`) werden durch fallible Methoden `.get(idx) -> Option<&T>` ersetzt.
- **R-2 Unsafe-Inseln.** `#![forbid(unsafe_code)]` in allen Crates außer `contextra-sys` und `contextra-simd`; jeder Block mit `// SAFETY:`. In `contextra-simd/src/lib.rs:28-29` wird `#![allow(clippy::missing_safety_doc, unused_unsafe)]` entfernt und sauber dokumentiert.
- **R-3 Determinismus.** Zeit nur über `Clock`, Zufall über `Rng`, keine `std::collections::HashMap`/`HashSet`. Persistente Strukturen nutzen `BTreeMap`/`BTreeSet`.
- **R-4 OS-Primitiven & Durable Write (`INV-FSYNC-1`).**
  - Zentral in `contextra-sys`: `DirLock` über `std::fs::File::try_lock()` (exklusiver OS-Advisory-Lock auf `.dirlock`, Datei wird beim Drop **nicht** gelöscht, um Race-Conditions mit neu öffnenden Prozessen zu verhindern!), `write_atomic`, `sync_dir`, `PlatformCaps`.
  - Einheitliches Temp-Namensschema: `.{zieldatei}.{pid}.{atomic_counter}.tmp` (`create_new`).
  - `INV-FSYNC-1`: Nach jedem fehlgeschlagenen `sync_all`/`sync_data`/`sync_dir` nach `rename` ist der Datei-/Journal-Handle irreversibel vergiftet (`ContextraError::Poisoned`); kein zweiter `fsync` auf demselben Handle.
  - Windows (Tier 2): `sync_dir` liefert typisiert `Err(ContextraError::DirSyncUnavailable { path })`, niemals ein stilles `Ok(())`.
- **R-5 Nebenläufigkeit & widerspruchsfreie Lock-Ordnung.** Ring 0 ohne `tokio`; kein `.await` unter synchronem Lock (`parking_lot`). Verbindliche, streng aufsteigende Lock-Rangordnung in `contextra-store` (`lsm/lock_order.rs`, unter `cfg(debug_assertions)` per task-/thread-lokalem Stack geprüft):
  - `100 RANK_FLUSH_MUTEX` (`tokio::sync::Mutex` — äußere Serialisierung von Flush-Läufen; nie unter `commit_mutex`)
  - `150 RANK_ERASURE_KERNEL` (`tokio::sync::Mutex` — `StoreErasureKernel::state`, streng nach `100 RANK_FLUSH_MUTEX` und vor `200 RANK_COMMIT_MUTEX`; `publish_gate` erwirbt `150 → 200 → 960`)
  - `200 RANK_COMMIT_MUTEX` (`tokio::sync::Mutex` — Commit-Batch + kurzer MemTable/WAL-Swap in `flush`)
  - `250 RANK_PENDING_COMMIT_QUEUE` (`parking_lot::Mutex` — synchron, nie über `.await`)
  - `350 RANK_CATALOG_MUTEX` (`tokio::sync::Mutex` — Manifest-Append + SSTable-Swap)
  - `400 RANK_STATE_RWLOCK` (`tokio::sync::RwLock` — aktive/immutable MemTables)
  - `450 RANK_WAL_PTR_RWLOCK` (`tokio::sync::RwLock` — `LsmStorage::wal`)
  - `500 RANK_WAL_TRUNCATE` (`tokio::sync::Mutex` — `Wal::truncate_lock`)
  - `550 RANK_WAL_HMAC` (`parking_lot::Mutex` — `Wal::last_hmac`, nur MFW3, nie über `.await`)
  - `600 RANK_SSTABLES_RWLOCK` (`tokio::sync::RwLock` — Write-Haltedauer < 100 µs, nie über I/O)
  - `700 RANK_MEMTABLE_SHARDS` (`parking_lot::RwLock` — 16 Hash-Shards, Blatt-Lock)
  - `800 RANK_MANIFEST_MUTEX` (`tokio::sync::Mutex` — `Manifest::file`)
  - `850 RANK_DOCUMENT_INTENT` (`parking_lot::Mutex` — `intent_locks`, Blatt-RAM-Lock)
  - `900 RANK_OBSERVER_REGISTRY` (`parking_lot::RwLock` — Blatt-RAM-Lock)
  - `950 RANK_BLOCK_CACHE` (`parking_lot::RwLock` — 64 SIEVE-Shards, Blatt-RAM-Lock)
  - `960 RANK_ERASURE_GATE` (`parking_lot::RwLock` — `StoreGate::snap`, Blatt-RAM-Lock, nie über `.await`)
- **R-6 Fehlerdesign (`size_of::<ContextraError>() <= 24`).**
  - Statischer Assert in `crates/contextra-types/src/error.rs`: `const _: () = assert!(std::mem::size_of::<ContextraError>() <= 24);`.
  - Text-Varianten halten `Box<str>` (16 B statt 24 B `String`), Mehr-Feld-Varianten (`WalCorruption`, `ChecksumMismatch`, `WalTruncationDetected`, `Timeout`, `LimitExceeded`, `CapabilityUnsupported`, `OrphanedVectorReference`, `CrossDeviceLink`) halten `Box<...Detail>` (8 B).
  - Entfernte Varianten: `Bincode`, `HnswConnectivityDegraded`, `GraphRepairFailed`, `Cluster`, `ModelLoad`, `Plugin`, `KvDeleteModeConfig`, `KvQuantization`. (`ContextraError::Erased` bleibt als 0-Byte-Unit-Variante erhalten; beeinflusst `size_of::<ContextraError>() <= 24` nicht und wird für `StoreGate` / `D-06` benötigt.)
  - Neue Varianten am Ende: `Poisoned { reason: Box<str> }`, `DurabilityOutcomeUnknown { reason: Box<str> }`, `DirSyncUnavailable { path: Box<str> }`.
- **R-7 Supply Chain: 0 Advisories, 0 `bincode`, minimales `tokio`.**
  - Entfernt aus dem gesamten Workspace: `ed25519-dalek`/`curve25519-dalek` (`RUSTSEC-2026-0620`), `lru` (`RUSTSEC-2026-0253`), `scc` (`RUSTSEC-2026-0205`, in `mcp` ungenutzt, in `graph/hyperedge.rs` durch `BTreeMap` ersetzt), `sled` aus `contextra-bench/Cargo.toml` (entfernt transitiv `fxhash` `RUSTSEC-2025-0057`, `instant` `RUSTSEC-2024-0384` und doppeltes `parking_lot 0.11`), `bincode` (`RUSTSEC-2025-0141`) und `flatbuffers`.
  - `tokio`, `rustix`, `cpufeatures` per `cargo update` aktualisieren; Root-`Cargo.toml` setzt `tokio = { version = "1", default-features = false }` (jedes Crate aktiviert nur benötigte Features).
  - Persistenz-Ersatz für die zwei einzigen produktiven `bincode`-Stellen (`AGENTS.md` Regel 3):
    1. `contextra-text`: `TextIndexMetadata` (`magic b"CTM2" | total_docs:u64le | total_terms:u64le | sum_doc_lens:u64le`, 28 B) und Forward-Index `fw:{doc_id}` (`magic b"CTF2" | count:u32le | [len:u32le | utf8]*`) mit goldenen Roundtrip-/Korruptions-Fixtures.
    2. `contextra-graph`: Versionierter Little-Endian-Codec (`b"CGE3"`, `b"CGP3"`, `b"CGH3"`) für `Entity`, `PersistedEdgePayload`, `HyperEdge` mit goldenen Roundtrip-/Korruptions-Fixtures.
    3. **0.1.0-Format-Cut (Sekundärindizes):** Da Primärdokumente im LSM als `serde_json` (`StoredDocument`) vorliegen, liefern ältere `bincode`-Sekundärindizes ohne Magic-Header ein typisiertes `FormatIncompatible` (bzw. `Serialization`), worauf `Collection::open` einen einmaligen deterministischen Index-Rebuild aus dem LSM auslöst (keine fehleranfälligen handgeschriebenen `bincode`-Decoder).
  - `deny.toml` hält `RUSTSEC-2025-0141` (`bincode`) als einzige befristete Ausnahme bis zum Abschluss von `R1.3`; ab `R1.3` gilt **`advisories.ignore = []` (0 Ausnahmen)**.
- **R-8 Prüfsummen.** CRC-32 IEEE (`crc32fast`) für alle Frame-/Block-/Header-Prüfsummen; `blake3` für Vollintegrität von Snapshot-Dateien (HNSW v3, Checkpoints).
- **R-9 Build-Profile & Test-Konsolidierung.** `[profile.release]` setzt `lto = "thin"` (ohne `codegen-units = 1`, `overflow-checks = false` in `[profile.bench]`); für Release-Binaries existiert `[profile.release-dist]` (`inherits = "release"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`). Alle Crates mit > 5 Integrationstest-Dateien (`vector`, `graph`, `engine`, `crypto`, `text`, `mvcc`, `rank`, `checkpoint`, `contextra`) konsolidieren analog `store` über `autotests = false` auf maximal 4–8 Test-Binaries je Crate.

---

## 5. Lösch- und Collection-Lebenszyklus (MSA v3.2 / D-34 Rev. 6)

1. **`delete(doc_id)` (leichtgewichtiges Retire — synchron & crash-konsistent):**
   - Liest innerhalb einer Transaktion `fw:{doc_id}` (Term-Liste des Dokuments), setzt den Dokument-Tombstone, setzt pro Term den Text-Tombstone, löscht `fw:{doc_id}`, entfernt `doc_id` aus dem `FilterIndex` (`RoaringBitmap`) und markiert zugehörige Graph-Kanten als tombstoned → `storage.commit(tx)`.
   - Nach erfolgreichem Commit: HNSW markiert den Knoten in `deleted_nodes` und überschreibt den Vektor-Slot im RAM mit Nullen (`zeroize`).
   - **Crash-Konsistenz LSM ↔ HNSW-Snapshot:** (a) Beim Öffnen (`Collection::load_index()`) werden alle LSM-Deletes/Inserts seit `hnsw.last_tx_id()` deterministisch gegen den geladenen HNSW-Snapshot abgeglichen (`deleted_nodes` + `zeroize`). (b) Die Hydration überspringt Vektor-/Text-Treffer, die zum Snapshot `seq` im LSM nicht mehr existieren, sauber (kein Phantom-Treffer, kein `OrphanedVectorReference` für regulär gelöschte Docs).
   - **Semantik (`D-01`):** Ab `seq > commit_seq` ist das Dokument in **allen** Lesepfaden (Get, Scan, Vector, BM25, Graph) logisch unsichtbar; es gibt ohne `erase()` oder `compact()` keine Frist/Zusage physischer Byte-Entfernung.
2. **`erase(target, opts)` (schlanke, durable Löschkette — G1 + G3 auf Dateisystemebene):**
   - Unterstützte Ziele: `EraseTarget::{Document, Collection, Tenant}` im einheitlichen Mandanten-Keyspace `t:{tenant_id}:...` (`D-37`).
   - **G1 (synchron, ungedrosselt):** `StoreErasureKernel::accept` + `publish_gate` unter `commit_mutex` → atomarer Copy-on-Write-`StoreGate`-Snapshot (`~1 ns` `AtomicBool::load(Acquire)` im Normalbetrieb ohne offene Jobs) + RAM-Masking (`on_gate`) auf allen registrierten Layern.
   - **G3 (resumable Hintergrund-Worker `erasure_worker`, 0 Idle-CPU via `Notify`; `AwaitLevel::Purged` überspringt Koaleszenzfenster):**
     - Feste Reihenfolge (`LayerOrder`): `TextErasure` → `GraphErasure` → `HnswErasure` → `StoreErasureKernel::purge_store` (`MemTable::retain`, 1:1-SSTable-Rewrite mit Manifest-`Replace`/`Remove` + `BlockCache::evict_file`, `erase_wal_cut` + `PendingDelete`).
   - **Verbindliche Härtungen (`R0.3a`):**
     - (a) **`KernelStoreScanner` auf `ResolvedScope` (`K-51`):** Echte Scope-Prüfung gegen MemTable, SSTable-Streams und WAL-Records (inkl. verschlüsselter `MFW3`-Frames) statt pauschaler `t:{tenant}:`-Präfixprüfung oder grober `[first_key..=last_key]`-Überlappung.
     - (b) **Lazy / kleine Journal-Reserve (P2):** `Journal::open` allokiert bei neu geöffneten DBs keine 8 MiB vorab (lazy Anlage beim ersten `erase()` oder Default-Reserve ≤ 64 KiB).
     - (c) **Vollständige Layer-Verdrahtung & dynamische `expected_layers`:** `Collection`-Öffnen (`collections.rs`) registriert `TextErasure`, `HnswErasure` (inkl. Behebung des `erased_docs`-Memory-Leaks sowie on-disk HNSW-Compact-Save/Unlink) und ein schlankes `GraphErasure` (`CsrGraph::tombstone` + `compact`) in `LayerRegistry`; `StoreErasureKernel::accept` übernimmt erwartete Layer dynamisch statt nur der 3 Store-Layer.
     - (d) **Ehrliche Garantiegrenzen (`AGENTS.md` Regel 8):** `Guarantee::purged` bedeutet ausschließlich Entfernung aus allen aktiven Contextra-Dateien. Externe Checkpoints/Backups werden ohne `CheckpointErasure`-Subsystem ehrlich unter `ErasureException::OutOfScopeExternalCopies` ausgewiesen. Keine `DeletionProof`s, kein `StoreLedger`, kein `MediaScrub`, kein `ErasureProfile::Regulated`.
3. **`drop_collection(name)` (über `drop_collection_with_erasure`, `D-06`):**
   - Startet `erase(EraseTarget::Collection { tenant, collection })` mit `AwaitLevel::Gated`, entfernt das Collection-Handle nach G1 aus der Registry und deregisteriert Layer nach `Completed` (inkl. Entfernen von `hnsw_{tenant}_{col}.idx` und `__col_idx:\x00{col}`).
   - Namenswiederverwendung erst nach `ErasureState::Completed`; vorherige Neuanlage liefert deterministisch `Err(ContextraError::Erased)`.
4. **`compact()` (expliziter physischer GC):**
   - Unabhängig von `erase()`: LSM-Major-Compaction (verwirft alle Tombstones unterhalb des kleinsten aktiven Snapshot-Pins), Text-Posting-Kompaktierung (`plb:` neu schreiben, `tbs:`/`pl:` bereinigen) und HNSW-Compact-Save (neuer Snapshot v3 ohne `deleted_nodes`).
5. **Kompatibilität mit Alt-Verzeichnissen:** Existiert beim Öffnen einer älteren Datenbank `<data_dir>/erasure/` noch ein altes `ledger.log`, wird dieses protokolliert und ignoriert; `journal.log` und `pending-delete.list` werden vom `StoreErasureKernel` regulär weitergeführt.

---

## 6. Storage Engine, MVCC & Ports (`contextra-store`, `contextra-mvcc`, `contextra-ports`)

### 6.1 `MemTable` (`S-01` — endgültiges Design)

Das fehlerhafte Zwei-Band-Sharding (`memtable.rs:79-250`, das Byte 1 verwarf und 100 % aller `t:...`-Keys auf Shard 7 legte) wird vollständig ersetzt durch:
- **Reines deterministisches Hash-Sharding über den gesamten Key:** 64-Bit-FNV-1a / fester `ahash`-Seed *(→ präzisiert durch Erratum `E-43`/`D-41`: XXH3-64, Seed 0)*, `shard = (hash as usize) & (SHARD_COUNT - 1)` (`SHARD_COUNT = 16`).
- **Punktzugriffe (`get`, `get_at_seq`, `insert`, `delete`):** $O(1)$ Shard-Auswahl, gleichmäßige Lastverteilung für alle Tenant-, System- und User-Keys.
- **Range- & Prefix-Scans (`scan`, `scan_prefix`):** Deterministischer **16-Wege-`BinaryHeap`-Merge** über `BTreeMap::range(start..end)` aller 16 Shards mit Early-Exit nach `limit` Treffern. **Lock-Regel (`R-5`):** Es werden niemals `parking_lot::RwLockReadGuard`s über ein `.await` (SSTable-I/O) gehalten; der Merge zieht synchron gepufferte Batches (`MEMTABLE_SCAN_BATCH = 256` Keys pro Refill ab `cursor`) und gibt alle Read-Guards vor jedem `.await` frei. Alle Sonderfall-Konstanten (`HASH_BAND_*`, `RESERVED_PREFIXES`, `band_overlap`) entfallen.

### 6.2 WAL v4 & `DurabilityMode` (`S-04`, `D-31` — bytegenau & kompatibel)

`contextra_types::DurabilityMode` hat exakt drei Varianten:
1. **`DurabilityMode::Synced` (Default):**
   - **Unverschlüsselt (`encryption_passphrase == None`):** Schreibt **`WAL_V4_HEADER = *b"MFW4"`**. Frame-Layout:
     `len:u32le | crc32:u32le | seq_no:u64le | op_type:u8 | tx_id:u64le | [key_len:u32le | key | val_len:u32le | val]` (`crc32` = CRC-32 IEEE über alles ab `seq_no`). Spart **64 Bytes pro WAL-Eintrag** gegenüber `MFW3` und eliminiert `Wal::last_hmac` + SHA-256 komplett im Standardpfad. `fsync` pro Group-Commit-Batch.
   - **Verschlüsselt (`encryption_passphrase == Some(...)`):** Schreibt weiterhin **`MFW3`** (AES-256-GCM-SIV + verketteter HMAC-SHA256).
   - **Replay-Kompatibilität:** `Wal::replay` erkennt `MFW2`, `MFW3` und `MFW4` anhand des 4-Byte-Headers (Migrationstest + goldene Fixtures für alle drei Versionen Pflicht).
2. **`DurabilityMode::Buffered`:** Identisches Dateiformat wie `Synced`, aber ohne `fsync` pro Commit (`flush()` und `close()` führen `fsync` aus).
3. **`DurabilityMode::MemoryOnly`:** Öffnet keine WAL-Datei, ruft weder `prepare_batch` noch `lock_truncate` auf; reine MemTable-Ausführung.

### 6.3 Group-Commit, Flusher & Zero-Copy-Write (`S-03`, `S-04`)

- `LeaderCancelGuard::drop` (`write.rs:768-780`): `pending_commit_queue` wird von `tokio::sync::Mutex` auf synchrones `parking_lot::Mutex` (`RANK_PENDING_COMMIT_QUEUE = 250`) umgestellt → `.lock()` im `Drop` ist blockierfrei (< 1 µs) und kann niemals still scheitern (Livelock ausgeschlossen).
- `commit_mutex` über `fsync` (`D-26` Option B) ist als Dauerarchitektur festgelegt (belegt: 1,00 `fsync`/Commit bei 1 Writer, 25,6 Commits/`fsync` bei 32 Writern auf `ext4`). `commit_tests.rs:391` wird ehrlich in `test_group_commit_leader_holds_commit_mutex_across_append` umbenannt.
- Write-Buffer (`TxBuffer` → `StagedCommitOp` → `WalOp` → `MemTable`) hält Schlüssel und Werte durchgängig als `bytes::Bytes` (`Bytes::clone` = atomarer Refcount statt 4–5× `Vec<u8>`-Heap-Kopien); `all_wal_entries` wird in `write.rs:947` nur geklont, wenn `storage.has_observers()` wahr ist.
- `wal/flusher.rs:348-358`: Beim Poison-Drain werden nur `WalCommand::Append`-Einträge mit `Poisoned` quittiert; der erste Nicht-`Append`-Befehl (`Truncate`, `Scan`, `Rewrite`) bleibt in `pending_cmd` erhalten. Doppelte Drain-Schleifen und `guards_len == 0` (`:397`) werden bereinigt; `flusher_last_hmac` entfällt.

### 6.4 `StorageEngine` Port (`S-05` — exakte Signatur)

In `crates/contextra-ports/src/storage.rs`:
- `pub type KvPair = (Bytes, Bytes);`
- `scan_prefix`, `scan_prefix_tracked`, `scan_prefix_at` und `scan` liefern `BoxFuture<'a, Result<Vec<KvPair>>>`.
- `scan_prefix_bounded` und `scan_bounded` liefern `BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>`.
- `put_batch` akzeptiert `&'a [KvPair]`.
- `LsmStorage` implementiert Scans über einen **lazy k-Way-Merge-Iterator** (MemTable + Immutable MemTables + überlappende SSTables) mit direktem Seek auf `start`/`cursor`, echtem Early-Stop bei `limit`, aktivem `MAX_SCAN_MERGE_ACCUMULATOR = 100_000` in **allen** ungeboundeten Pfaden (`check_accumulator = true`) und Aufruf von `ReadSet::record_prefix(tx_id, prefix)` in `scan_prefix_tracked`.

### 6.5 `contextra-checkpoint` (`S-07`)

- `hardlink_cloner.rs:223` klont ausschließlich `.sst`- und `MANIFEST`-Dateien (niemals `.tmp`), führt `sync_all` auf kopierten Dateien und `sync_dir` auf dem Zielverzeichnis aus; der tote `#[cfg(feature = "mvcc")]`-Block (`:50-55`) entfällt.
- **Verbindlicher Restore-Vertrag:** `Contextra::restore_checkpoint(id)` setzt `LsmStorage` auf `meta.tx_id` zurück und baut unmittelbar danach HNSW-, Text- und Graph-Indizes deterministisch aus dem wiederhergestellten LSM-Stand neu auf, bevor Lesepfade freigegeben werden.

---

## 7. RAG-Speicherkerne, Mandanten-Keyspace & Abruf-Hot-Path

### 7.1 Einheitlicher Mandanten-Keyspace (`D-37` / `M-01`)

Die bisherige Spaltung zwischen ungescopetem `db.collection(name)` und gescopetem `db.collection_for_tenant(name, tenant_id)` wird beseitigt:
- `TenantId::DEFAULT` ist definiert als **`TenantId(1)`** (`TenantId(0)` bleibt strikt `TenantId::SYSTEM` gemäß `INV-TENANT-1` in `contextra-types/src/types/domain/ids.rs:10,60-63` und stimmt bereits mit `McpServer::with_sandbox` in `contextra-mcp/src/server.rs:54` überein).
- `db.collection(name)` delegiert exakt an `db.collection_for_tenant(name, TenantId::DEFAULT)`.
- Alle Daten liegen kanonisch unter `t:{tenant_id}:...` über **eine einzige** `collections: RwLock<BTreeMap<(TenantId, String), Arc<Collection<...>>>>`-Registry.
- **Bestandsmigration:** Beim Öffnen prüft `Contextra`, ob ungescopete Legacy-Schlüssel ohne `t:`-Präfix vorliegen (`__col_idx:` oder Dokument-Keys) und migriert diese einmalig crash-sicher unter `t:1:`.
- `McpServer` verwendet denselben `tenant_id: TenantId` (Default `TenantId::DEFAULT`) für **jedes** Tool.

### 7.2 Hybrid-Search-Pipeline & `RoaringBitmap`-Filter (`contextra-engine` & `contextra-rank`)

Verbindlicher Ablauf jeder Query in `Collection`:

1. **Snapshot-Pin (kein TOCTOU):** Vor jeder Signal- oder ACORN-Ausführung wird `seq = storage.last_seq_no().await?` gelesen und per `PinGuard` (`pin_checkpoint(seq)`) für die gesamte Query-Dauer gepinnt.
2. **RAM-Metadatenfilter (`FilterIndex`, `R-01d`):** Jede `Collection` pflegt im RAM einen synchron bei Insert/Update/Delete aktualisierten `FilterIndex` (`BTreeMap<(Box<str>, ScalarValue), RoaringBitmap>` + `memory_types: BTreeMap<MemoryType, RoaringBitmap>`, `DocId` gemappt auf kompakte `u32`-interne Slot-IDs analog HNSW). Filter-Auswertung und Selektivitätsschätzung laufen in Mikrosekunden über Bitmap-Schnittmengen — **kein Full-Collection-LSM-Scan und keine doppelte Post-RRF-Filterung** mehr.
3. **Parallele Signalerfassung (`R-01a`):** `tokio::join!(vector_search_at(seq, allowed_bitmap), text_search_at(seq, allowed_bitmap))` parallel; falls Graph-Anchors gesetzt sind, werden **alle** Anchors (`&[EntityId]`, Fix für `builder_exec.rs:111`) an `personalized_page_rank_at` / `path_rag_at` übergeben; `query.on_signal_failure` wird strikt beachtet.
4. **Gewichtete RRF-Fusion (`§7.5`):**
   $$\text{score}(d) = \frac{w_{\text{vec}}}{k_{\text{rrf}} + \text{rank}_{\text{vec}}(d)} + \frac{w_{\text{text}}}{k_{\text{rrf}} + \text{rank}_{\text{text}}(d)} + \frac{w_{\text{graph}}}{k_{\text{rrf}} + \text{rank}_{\text{graph}}(d)}$$
   Verbindliche Defaults: **`k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35`** (per Query überschreibbar). Damit kann ein mittelmäßiger lexikalischer BM25-Treffer keinen exakten semantischen Rang-1-Treffer verdrängen.
5. **Exakt 1× Hydration & Snapshot-treues `supersedes` (`R-01b`, `R-01c`):** Nur die fusionierten Top-`k` Kandidaten (bzw. Top-`rerank_k`, Default `20` bei aktivem Cross-Encoder) werden einmalig via `storage.get_at_seq(doc_key, seq)` geladen. Die `supersedes`-Filterung wertet die bereits im geladenen Dokument enthaltenen Link-Metadaten unter demselben `seq` aus — **niemals `u64::MAX`**.
6. **Engine-Hygiene (`R-01e`):** `AutoExtractionState` liegt als Feld direkt auf `Collection` (`AUTO_EXTRACTION_REGISTRY` entfällt komplett); `auto-extraction-opt-out` leitet in `engine/Cargo.toml` an `contextra-types/auto-extraction-opt-out` weiter; `relate_bidirectional` läuft in **einer** Transaktion; `relate_n_ary` persistiert `predicate`, vermeidet `as u32`-Truncation und ruft `record_keys_with_old_values` + Drop-Rollback-Guard auf.

### 7.3 Vektor-Engine & SIMD (`contextra-vector`, `contextra-simd`)

- **Umfang:** `HnswIndex` + SQ8 + `mmap` (`default = ["std", "mmap", "simd", "ports-compat"]`) + ACORN. `diskann/` und `quantize_rabitq.rs` sind entfernt (`D-33`).
- **HNSW-Lesepfad (`core_search.rs:54-171`, präzisiert durch `E-43`/`D-43`):** Rein lesend (keine Arena-Mutation `try_relink_pruned_neighbors` im Suchpfad; Reparatur nur bei Rebuild/`compact()`); wiederverwendeter Thread-/Query-lokaler Scratch-Buffer statt Per-Node-`Vec<u32>`-Allokation; die 2 roten Mmap-Tests (`mmap_malformed_data_test`, `mmap_neighbor_validation`) werden behoben.
- **Concurrency (`D-35`):** Aktuelles Lock-Modell bleibt bestehen, bis `contention_bench` auf ≥ 8 dedizierten Kernen einen Reader-p99-Anstieg > 1,5× zeigt; erst dann erfolgt Umstellung auf `Arc<CoreSnapshot>`.
- **SIMD:** Integrierte NaN/Inf-Prüfung (`all_finite` fusioniert in die Distanz-Schleife für Cosine/L2/Dot auf Scalar, AVX2, AVX-512, NEON), sodass `compute_distance` (untrusted) ≤ 1,2× `simd_auto` erreicht; `KernelTable` wird `pub(crate)`; fehlerhafte unfehlbare Legacy-`u8`-Wrapper in `distance.rs` werden entfernt (nur `try_*_u8` bleiben).

### 7.4 Volltext-Engine (`contextra-text`)

1. **In-RAM Tombstone-Set (`R-02a`):** Aktive Text-Tombstones werden beim Öffnen der Collection einmalig mit explizitem Präfix `__txt:{col}:tbs:` (ohne `take_while(|&b| b != b'0')`!) in ein `RwLock<BTreeSet<DocId>>` geladen und bei `delete`/`compact` gepflegt → `wand.rs` führt **0 LSM-Scans pro BM25-Query** aus und benötigt im `search_bm25`-Pfad keinen Clone des Sets.
2. **Delta-Posting-Buffer (`R-02b`, $O(1)$ Insert):** `upsert_document` schreibt pro Term nur den Einzel-Eintrag `pl:{col}:{term}:{doc_id_be}` ins LSM und hängt das Posting nach `commit()` an einen `DeltaPostingBuffer` im RAM an. Erst ab `>= 4_096` gepufferten Postings pro Collection oder bei `flush()`/`compact()` werden betroffene Terme gebatcht zu `plb:{col}:{term}` (V2 Delta-Varint + Block-Max) verschmolzen.
3. **SIEVE-Posting-Cache mit Byte-Budget (`R-02c`):** `ResidentPostingIndex` nutzt SIEVE-Eviction mit `max_bytes: usize` (Default **64 MiB** je Collection) und exakter `memory_usage_bytes`-Zählung. Transaktions-Updates liegen bis `commit()` in einem Staging-Buffer (keine Dirty Reads; `rollback()` verwirft nur den Staging-Buffer in $O(1)$ statt `resident_index.clear()`).
4. **Korrektheit (`R-02d`):** `posting_list.rs:219` kodiert `DocId` unter `docid-128` als 128-Bit-Varint/LE16 ohne `as u64`-Truncation; `compound_splitter.rs:234` prüft `min_component_len` für jede Teilkomponente (abgesichert durch ≥ 500-Komposita-Golden-Test); `text_bench` nutzt deutschen Text für die deutsche und englischen Text für die englische Pipeline.

### 7.5 Graph-Engine (`contextra-graph`)

1. **Dreiteilung der Datenstruktur (`R-03b`):**
   - `CsrBase` (unveränderlich hinter `Arc`: komprimierte CSR-Arrays `offsets`, `targets`, `weights`, `tx_valid_froms/tos`, `source_doc_ids`, `entities`, `id_map`).
   - `GraphDelta` (hinter `Arc`: inkrementelle Adjazenz-Listen, `tombstoned_edges`, `hyperedges` mit `BTreeMap` statt `scc::HashMap`; Kompaktierung in neues `CsrBase` erst ab `delta_edges >= max(4_096, base_edges / 8)`).
   - `GraphWriterState` (hinter `parking_lot::Mutex`, komplett außerhalb des Reader-Snapshots: `staged_entities`, `staged_edges`, `staged_removals`).
2. **Zero-Copy-Snapshot-PPR (`R-03a`):** `personalized_page_rank_at` (`ppr/snapshot.rs`) arbeitet direkt auf einer allokationsfreien `SnapshotGraphView<'_>(&CsrBase, &GraphDelta, seq)` — kein `GraphInner`-Klon und kein `compact()` im Query-Pfad.
3. **Zero-Panic & Release-Tests (`R-03c`):** Die 3 `.expect()` in `cow.rs:176,183,283` entfallen; die 2 Debug-Assert-Tests in `csr/tests/basic_tests.rs` erhalten `#[cfg(debug_assertions)]`; die harte `>= 50x`-Wanduhr-Assertion in `ppr/tests/context_tests.rs:780` wandert in Criterion.

### 7.6 MCP-Server & Dogfooding (`contextra-mcp`, `contextra-dev`)

- **Tool-Oberfläche (`sandbox.rs`, `tools_erase.rs`):** `contextra_search`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_insert`, `contextra_upsert` (ruft `col.upsert()` auf!), `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`, `contextra_compact` sowie `contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run` (geschützt durch `allow_erase` + `confirm: true`). Entfernt: `contextra_forget`.
- `contextra_explain` gibt den echten `ProvenanceRecord` der Hybrid-Fusion zurück.
- **Embedder-Konfiguration:** Über CLI/Env wählbar zwischen `ollama` (`contextra-infer-ollama`), `onnx` (`contextra-infer-onnx`) und `mock` (nur für Offline-Tests).
- **Dogfooding (`contextra-dev`):** Nutzt ausschließlich die öffentliche `contextra`-Fassade (Ring 4), führt Datei-Reindexierung in **einer** atomaren Transaktion pro Datei aus (Delete alter Chunks + Insert neuer Chunks + BLAKE3-Hash-Update gemeinsam committet), lädt `hnsw` beim Start von Disk und deckt 100 % des Zielkorpus ab.

---

## 8. CI, Werkzeuge & Verbindliche Benchmark-Gates

### 8.1 Verbindliche GitHub-Actions-CI (`.github/workflows/ci.yml`)

Integriert `python3 tools/erasure_gates.py` (`G-1`..`G-3`) und ersetzt das isolierte `erasure-gates.yml`; bei jedem PR blockierend:
1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace --locked` (inkl. `tests/arch` Layering- & Unsafe-Insel-Prüfung gegen `capabilities.toml`)
4. `cargo deny check` & `cargo audit` (`advisories.ignore = []`)
5. `tools/check_release_without_fault_code.sh` + `python3 tools/erasure_gates.py` + Feature-Boundary-Check auf `contextra`
6. Nightly / Pre-Release: Loom (`contextra-mvcc`, `contextra-store`), Miri (`contextra-sys`, `contextra-simd`-Fallback, WAL/Manifest/Vector-Parser), Fuzz-Smoke (WAL, Manifest, HNSW-v3).

### 8.2 Scanner- & Runner-Korrekturen (`tools/contextra_bench_all.py`)

- `panic_surface()` überspringt alle Dateien unter `**/tests.rs`, `**/tests/**`, `**/*_tests.rs`, `#[cfg(test)]`-Blöcke, `#[cfg(loom)]`-Module sowie Kommentare/Strings.
- `unsafe_count()` lexed Rust-Strings und Kommentare aus, bevor `\bunsafe\b` gezählt wird.
- `summary.md` meldet Miri/ASan/TSan/Loom nur bei Status `PASS` als verifiziert.
- Build (`cargo test --release --no-run`) und Lauf werden getrennt; `CARGO_BUILD_JOBS` wird auf `min(nproc, available_ram_gib // 2)` begrenzt.

### 8.3 Quantitative Abnahmekriterien (auf validiertem Host: ext4/xfs, Swap = 0, CV < 15 %)

| Domäne | Harte Abnahmeschwelle |
| --- | --- |
| **Store vs. `redb`** | `sequential_write` ≤ 1,5× · `mixed_workload` ≤ 2,0× · `random_read` ≤ 1,0× · `range_scan` ≤ 1,5× |
| **SIMD / Vector** | `vector_trusted` ≤ 1,2× `simd_auto` · `compute_distance` (untrusted) ≤ 1,2× `simd_auto` |
| **Text** | Insert-Skalierung `10k` vs `1k` Docs ≤ 12× (linear, kein $O(N^2)$) · 0 LSM-Scans in `wand.rs` · RAM ≤ `max_bytes` |
| **Graph** | Mutation `5k/15k` vs `1k/3k` ≤ 6× · `scale_100k` ≤ 4 GiB RSS · Snapshot-PPR 0 Graph-Kopien |
| **LLM-RAG-Qualität** | ≥ 60 Queries über 100 % Repo-Korpus: Hybrid-MRR & R@5 ≥ bester Einzel-Retriever · p50-Query < 10 ms |
| **Zielwerte `E-43` (R1-Host, `D-39`…`D-45`)** | RRF 2×10k ≤ 600 µs · SSI 1M/1k-Historie ≤ 2,0× · ungecachter Punktzugriff ≤ 2 µs · `range_scan` ≤ 1,2× `redb` · `lsm_open_close` ≤ 5 ms · HNSW Recall@10 ≥ 0,95 (geclustert, `ef=64`) · Hybrid p50 ≤ 2 ms / p99 ≤ 8 ms · Hyperedge-Insert ≤ 5 µs/Kante |

---

## 9. Abhängigkeitsgeordneter Arbeitsplan (`R0`–`R4`, 1 WP = 1 PR)

| WP | Scope | Exakter Lieferumfang & Abnahme |
| --- | --- | --- |
| **R0.1** | Workspace, CI, Profile | `cargo fmt --all`; `[profile.release]` auf `lto = "thin"` + `[profile.release-dist]`; `.cargo/config.toml` (`xtask`), `clippy.toml` (`governance/`), `Cargo.toml` (`contextra-index`, `flatbuffers`, `tokio` minimal) bereinigen; Test-Binaries konsolidieren; `.github/workflows/ci.yml` + repariertes `tests/arch` aktivieren. |
| **R0.2** | Rückbau Welle 1 (`crypto`, `durable-fs`, `sys`, `license`, `deny`) | `crates/contextra-durable-fs/` löschen (`D-27`); tote `contextra-crypto`-Module (~4,35k LOC inkl. `deletion_proof/`/`ed25519_proof.rs`, während `hkdf_expand`/`ledger_mac` ~30 LOC für `StoreErasureKernel` bleiben) löschen (`D-29`); `sys/{vault,mlock}` löschen (`D-30`); `ports/license.rs`, `ports/plugin.rs`, `PerformanceProfile`, `OpenFastGate` löschen (`D-31`); `sled` aus `bench`, `scc` aus `mcp`/`graph`, `LruCacheBackend` aus `store` entfernen; `tokio`/`rustix`/`cpufeatures` updaten; `clippy` + `cargo audit`/`cargo deny check` grün (mit exakt 1 befristeter Ausnahme `RUSTSEC-2025-0141` für `bincode` bis `R1.3`). |
| **R0.3a** | Erasure-Entschlackung & Fertigstellung Löschkern (`§5`, `D-34` Rev. 6) | Compliance-/Altlasten-Mantel (`FlushPurgeFence`, `StoreLedger`/`ports/ledger.rs`, `store/src/scanner/`, `text/inverted/purge.rs`, `vector/compat/purge.rs`, `graph/purger.rs`, `ErasureProfile::Regulated`, `CheckpointTaintPolicy`, Scheintest `test_tdel_3`) entfernen; `KernelStoreScanner` (`K-51` auf `ResolvedScope`), `Journal::open` (lazy/≤ 64 KiB Reserve) und dynamische `expected_layers` fixen; `TextErasure`, `HnswErasure` (Leak-Fix + on-disk Persist/Unlink) und schlankes `GraphErasure` in `LayerRegistry` verdrahten; `deletion_e2e::test_tdel_1` (inkl. Zweitdokument im selben Tenant) und `test_tenant_drop_collection_invalidates_cache_and_clears_data` (`D-06`) grün. |
| **R0.3b** | Rückbau Welle 2b (Tote RAG-Module & `ingest`) | `vector/{diskann,quantize_rabitq}`, tote `graph`- (~4,9k LOC) und `rank`-Module (~2,3k LOC) sowie `crates/contextra-ingest/` entfernen (`D-32`, `D-33`). |
| **R1.1** | `sys`, `types`, `store` Fundament | `size_of::<ContextraError>() <= 24` + `bincode` aus `types`/`vector`/`engine` entfernen (`R-6`, `R-7`); echter `DirLock` (`File::try_lock`), `write_atomic`, `sync_dir`, `DirSyncUnavailable` in `contextra-sys` (`R-4`). |
| **R1.2** | `store`, `mvcc`, `ports` Korrektheit & WAL v4 | `MemTable` Hash-Sharding + 16-Way-Merge (`S-01`); `WAL_V4_HEADER` (`MFW4` CRC-32 Default) + `DurabilityMode::{Synced,Buffered,MemoryOnly}` (`S-04`); `LeaderCancelGuard` auf `parking_lot::Mutex`, Lock-Ordnung (`R-5`) + Debug-Checker, `flusher.rs` Poison-Drain (`S-03`); alle 17+1 roten Store-Tests grün; `contextra_bench_all.py` Scanner-Fixes (`§8.2`). |
| **R1.3** | `text`, `graph` Persistenz & `checkpoint` | Binär-Codecs (`CTM2`/`CTF2`, `CGE3`/`CGP3`/`CGH3`) + Rebuild bei fehlendem Magic-Header implementieren → `bincode` workspace-weit entfernt, `deny.toml` auf **`advisories.ignore = []`** (`R-7`); `checkpoint` `.tmp`-Fix + Index-Rebuild-Restore-Vertrag (`S-07`). |
| **R2.1** | `ports`, `store` Zero-Copy-Scans | `StorageEngine` auf `KvPair = (Bytes, Bytes)` umstellen, lazy k-Way-Merge (MemTable-Batches `256` ohne Guard über `.await`) mit `limit`-Pushdown, `check_accumulator = true` und `ReadSet::record_prefix` (`S-05`); `Bytes`-Zero-Copy im Write-Pfad; `range_scan` ≤ 1,5× `redb`. |
| **R2.2** | `text` Skalierung & Korrektheit | In-RAM Tombstone-Set (`0` LSM-Scans in `wand.rs`, Fix `'0'`-Bug `R-02a`); `DeltaPostingBuffer` ($O(1)$ Insert `R-02b`); 64-MiB-SIEVE-Cache + Staging-Buffer (`R-02c`); `docid-128` + `compound_splitter` Teilwort-Fix + Golden-Tests (`R-02d`). |
| **R2.3a** | `graph` Skalierung & Zero-Panic | `CsrBase` + `GraphDelta` + `GraphWriterState` (`R-03b`), Zero-Copy-`SnapshotGraphView` für PPR (`R-03a`), 0 `.expect()` in `cow.rs` + 3 Release-Tests grün (`R-03c`). |
| **R2.3b** | `vector`, `simd` Skalierung & Distanz | HNSW read-only Search mit Scratch-Buffer + 2 Mmap-Tests grün; fusionierte SIMD-`all_finite`-Distanz ≤ 1,2× (`§7.3`). |
| **R2.4** | `engine`, `rank`, `contextra` Hot-Path & Konsolidierung | `contextra-db` auflösen (`D-28`); kanonischer Keyspace `TenantId::DEFAULT = TenantId(1)` + Legacy-Migration nach `t:1:` (`D-37`); `FilterIndex` (`RoaringBitmap`), `PinGuard`, `Vector ∥ Text`, gewichtetes RRF (`1.0 / 0.65 / 0.35`), 1× Hydration nach RRF, Snapshot-treues `supersedes`, `AutoExtractionState` auf `Collection`, atomares `relate_*` (`§7.2`). |
| **R3.1** | `infer-ollama`, `infer-onnx`, `mcp`, Dogfooding | `infer-ollama` (`futures-util`-Fix) und `infer-onnx` (`default = []`, `load-dynamic` ohne CI-Download) in Workspace & `capabilities.toml` aufnehmen; `contextra-mcp` (`contextra_upsert`-Fix, echte Provenance, `ollama`/`onnx`-Features, einheitlicher Tenant); `contextra-dev` auf `contextra`-Fassade + atomare Datei-Tx + ≥ 60-Query-Eval-Suite über 100 % Repo (`§7.6`, `§8.3`). |
| **R4.1** | Validierter Gesamtnachweis | Vollständiger Lauf von `contextra_bench_all.py` + Nightly Deep-Checks (Loom, Miri, Fuzz) auf sauberem Zielhost (`Swap = 0`, `ext4`/`xfs`, ≥ 8 Kerne): **0 FAIL, 0 ABGEBROCHEN**, alle Schwellen aus §8.3 erfüllt. |

---

## 10. Arbeitsregeln für Agenten

1. **Toolchain:** `rust-toolchain.toml` pinnt `1.89.0` (via conda-forge/micromamba; lokal als Fallback `RUSTUP_TOOLCHAIN=stable`).
2. **Isolierte Pakete:** Strikte Umsetzung von genau **einem** WP aus §9 pro PR. Bei Bugfixes zuerst den reproduzierenden roten Test schreiben.
3. **Normtreue:** Keine Abweichung von dieser Spezifikation ohne dokumentiertes Erratum in Anhang A samt `Datei:Zeile`-Beleg.
4. **Abnahme je PR (DoD):** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, `cargo deny check` grün; `capabilities.toml` synchron zu §3.1; ehrlicher Prüfbericht im PR.

---

## Anhang A – Verbindliches Entscheidungsregister (`D-27` … `D-45`, Errata `E-34`, `E-43` & Statusabgleich)

Vollständiger Wortlaut und Historie `D-01`…`D-45`: [`docs/ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) (Rev. 7).

| ID | Endgültige Entscheidung |
| --- | --- |
| **D-27** | `crates/contextra-durable-fs/` löschen; `DirLock` (`File::try_lock`, ohne Unlink-on-Drop), `write_atomic`, `sync_dir`, `PlatformCaps` zentral in `contextra-sys`. |
| **D-28** | `crates/contextra-db/` löschen; `contextra` und `contextra-bench` hängen direkt an `contextra-engine`. |
| **D-29** | `contextra-crypto` auf `KeyManager` + `WalHmac` + `hkdf_expand`/`ledger_mac` (~830 LOC) reduzieren; Compliance-/Proof-Module inkl. `ed25519-dalek` (`RUSTSEC-2026-0620`) entfernen. |
| **D-30** | `contextra-sys/src/{vault.rs, mlock.rs}` und `volatile_vault` ersatzlos löschen. |
| **D-31** | `LicenseGate`, `FeatureRing`, `PerformanceProfile` löschen; `DurabilityMode::{Synced, Buffered, MemoryOnly}` mit `WAL_V4_HEADER` (`MFW4`, CRC-32 IEEE Default; `MFW3` bei Encryption). |
| **D-32** | `crates/contextra-ingest/` löschen (interner Chunker ≤ 300 LOC in `contextra`); `contextra-infer-ollama` und `contextra-infer-onnx` als optionale Ring-2-Adapter in den Workspace aufnehmen. |
| **D-33** | `vector/{diskann, quantize_rabitq}`, tote `graph`- (~4,9k LOC) und `rank`-Module (~2,3k LOC), `LruCacheBackend`, `sled`, `scc`, `bincode`, `flatbuffers` komplett entfernen → `deny.toml` mit `ignore = []`. |
| **D-34** | **Schlanker Löschketten-Kern bleibt; Compliance-/Scrub-Mantel und Alt-Purger entfallen (§5, Erratum `E-34`).** |
| **D-35** | Konkrete Hot-Path-Architektur: `MemTable` Hash-Sharding + 16-Way-Merge, `(Bytes, Bytes)`-Scan, `FilterIndex` (`RoaringBitmap`), `Vector ∥ Text`, gewichtetes RRF (`1.0/0.65/0.35`), 1× Hydration, `DeltaPostingBuffer` + 64-MiB-SIEVE-Cache, `CsrBase`+`GraphDelta`+Zero-Copy-PPR, fusioniertes SIMD-`all_finite`. |
| **D-36** | Verbindliche Workspace-CI (`.github/workflows/ci.yml`), `lto = "thin"` in `[profile.release]`, `size_of::<ContextraError>() <= 24`, konsolidierte Test-Binaries, korrigierte AST-/Token-freie Scanner in `contextra_bench_all.py`. |
| **D-37** | Einheitlicher Mandanten-Keyspace: `TenantId::DEFAULT = TenantId(1)` (`TenantId(0)` bleibt `SYSTEM`), `db.collection(name)` delegiert an `collection_for_tenant(name, TenantId::DEFAULT)`, automatische Einmal-Migration alter ungescopeter Keys nach `t:1:`. |
| **D-38** | Messvalidität vor Optimierung: Benchmarks messen nur die benannte Operation (`iter_batched`, konstanter Zustand); Recall-Gates auf geclusterten, normierten Daten + Repo-Korpus; Pflicht-Benches `hybrid_query_bench`, `ssi_validation_by_history_len`, `bloom_probe`, `hnsw_search_concurrent`. |
| **D-39** | `contextra-rank`: Fusionskern `fuse_weighted` über `DocId` (sort-merge, feste Signalreihenfolge, `select_nth_unstable` Top-k); `rrf_fuse` nur noch String-Adapter. |
| **D-40** | `contextra-mvcc`: SSI-Validierung `O(R · log K)` unabhängig von der Commit-Historie (`BTreeMap`-Indizes, Coarsened nur über `range(seq+1..)`); `with_sequence_log` (0 Produktionsaufrufer) entfällt. |
| **D-41** | XXH3 (`twox-hash` 2, MIT) für MemTable-Sharding und Bloom-Filter (SSTable **V5** mit `bloom_hash_id`); BLAKE3 nur für Integrität (`R-8`). |
| **D-42** | Store-Lesepfad: versiegelte SSTables über `contextra_sys::SealedMap` (zero-copy, ohne `spawn_blocking`); `StorageEngine::multi_get_at` (additiv). |
| **D-43** | HNSW-Suche strikt lesend inkl. Telemetrie (gesampeltes `try_write`), thread-lokaler `SearchScratch` mit Epoch-`VisitedSet`, SQ8-Rescoring, Flat-Scan bei kleinen Filtermengen, repräsentative Recall-Gates. |
| **D-44** | Engine-Latenzbudget: Kandidatenpool `max(4·k, 50)`, `O(1)`-Dokumentzähler, `tokio::join!`, 1× Hydration via `multi_get_at`; `hybrid_query_bench` p50 ≤ 2 ms / p99 ≤ 8 ms (R1, 100k×384). |
| **D-45** | Absolute Amortisationsziele für Graph-Mutation, BM25-Abfrage und Checkpoint-Erzeugung (zusätzlich zu den Verhältnisgates in §8.3). |

**Erratum `E-34` (2026-12-01, Basis `HEAD 7e17f1b58`):**
- **Belege am Code:** `crates/contextra-store/src/erasure/mod.rs:293-1764` (`StoreErasureKernel` vollständig implementiert), `crates/contextra-store/src/erasure/gate.rs:410-453` (`StoreGate` mit `~1 ns` `AtomicBool::load(Acquire)`-Fast-Path), `crates/contextra-store/src/erasure/journal.rs:1070-1115` (`Journal::open` mit 8-MiB-Vorab-Allokation → auf lazy/≤ 64 KiB umzustellen), `crates/contextra-store/src/erasure/purge_lsm.rs:714-802` (`KernelStoreScanner` mit `K-51`-Scope-Defekt), `crates/contextra-engine/src/erasure/driver.rs:1-544` (resumable Saga ohne Locks über Layer-Calls), `crates/contextra-engine/src/contextra_impl/lifecycle.rs:129-137` (`LayerRegistry::default()` leer), `crates/contextra/tests/deletion_e2e.rs:62-164` (`test_tdel_1` 60s-Timeout durch `K-51`, `test_tdel_3` `BLOCKED`-Scheintest).
- **Verifikation:** `cargo test -p contextra-store --lib erasure::` (14/14 PASS) und `cargo test -p contextra-store --test core erasure_` (12/12 PASS) belegen die Funktionsfähigkeit des Store-Kerns; `D-34` wird daher auf den Rückbau des unverdrahteten Compliance-/Scrub-/Alt-Purger-Mantels präzisiert, während der schlanke Löschketten-Kern erhalten bleibt und in `R0.3a` fertig verdrahtet wird.

**Erratum `E-43` (2026-12-02, Basis `HEAD ffd75a6b0`, Evidenz `evidence/bench-20261202T011303Z-b792f7f32/`) — Performance-Härtung (`D-38`…`D-45`):**
- **Belege am Code:** `crates/contextra-rank/src/fusion/rrf.rs:41-107` (String-/HashMap-Fusion, Vollsortierung; 2×10k = 11,46 ms), `crates/contextra-mvcc/src/ssi.rs:912,947,982,1041-1044` + `seq_log.rs:463-483` (SSI-Validierung `O(R·Historie)`), `crates/contextra-store/src/sstable/bloom.rs:90-91` (BLAKE3 je Bloom-Probe), `crates/contextra-store/src/sstable/reader.rs:789-799,881-896` (`spawn_blocking` je Blocklesevorgang; ungecachter Punktzugriff 9,4 µs), `crates/contextra-vector/src/hnsw/core_search.rs:79-84,173-176` + `partial_rebuild.rs:54` (Write-Lock und Allokationen im Suchpfad), `crates/contextra-vector/benches/hnsw_delete_search_bench.rs:29-36,105` (Recall nur auf Zufallsdaten), `crates/contextra-engine/src/collection/search/hybrid/query.rs:103,143,158,171` (sequenzielle Signale, `len()` je Query), `crates/contextra-checkpoint/benches/checkpoint_bench.rs:143-165` (wachsender Zustand), `crates/contextra-graph/src/csr/inner/mod.rs:170-175` (Deep-Clone).
- **Normänderungen:** (1) §6.1 — die Hash-Wahl „FNV-1a / fester `ahash`-Seed“ wird durch **XXH3-64** (`twox-hash`, Seed 0) ersetzt (`D-41`). (2) §6.2/§3.2-Format-Liste — SSTable **V5** (= V4 + Footer-Byte `bloom_hash_id`) mit Reader-Kompatibilität V3/V4/V5 (Regel 3, `D-41`). (3) §6.4 — `StorageEngine::multi_get_at` (additiv, Default-Implementierung) (`D-42`). (4) §7.3 — HNSW-Suchpfad inkl. Telemetrie lesend; das `0,514`-Recall-Gate aus der Crate-Doku entfällt zugunsten der Gates aus `D-43`. (5) §8.3 — die Abnahmetabelle wird um die R1-Gates aus `D-39`…`D-45` ergänzt; bestehende Schwellen bleiben als Mindestanforderung gültig, die `E-43`-Schwellen sind die Zielwerte für `R4.1`.
- **Verifikation:** statische Code-Lesung + Auswertung `bench_results.csv`; es wurde **kein** `cargo`-Lauf für `E-43` ausgeführt. Jede Entscheidung wird in ihrem Arbeitspaket rot-vor-grün mit dem genannten Gate nachgewiesen.

**Erratum `E-44` (2026-12-03, Basis `HEAD 3d61081cb`) — Loom-Cfg der Sync-Fassade (`D-02`, `B-06`):**
- **Beleg:** Unter globalem `RUSTFLAGS="--cfg loom"` schaltet `tokio` in seinen eigenen Loom-Modus und bricht mit `error[E0432]: unresolved import crate::sync::AtomicWaker` ab (`tokio-1.54.1/src/task/local.rs:9`; `evidence/bench-20261202T011303Z-b792f7f32/results.csv:106`, `logs/104_loom__mvcc.log`; am 2026-12-03 reproduziert).
- **Normänderung:** `contextra-sync` und `contextra-mvcc` schalten auf das eigene Cfg **`contextra_loom`** (`RUSTFLAGS="--cfg contextra_loom"`). Dies präzisiert `D-02` („`cfg(loom)`“), die Loom-Zeile in §3.1 und jede Nennung von `--cfg loom` für diese beiden Crates (§8.1, `crates/contextra-mvcc/{AGENTS,SPEC}.md` `DEC-04`).
- **Nicht umfasst:** `store`, `engine`, `vector`, `testkit` und `db` behalten ihre crate-eigenen `cfg(loom)`-Pfade, bis ihre Pakete migrieren; `check-cfg` führt beide Namen, der Runner wählt das Cfg je Crate.

**Erratum `E-45` (2026-12-03, Basis `HEAD 5e6017a09`) — Commit-Register mit Per-Key-Historie (`D-40`):**
- **Beleg:** Mit dem in `D-40` genannten Modell `exact: BTreeMap<Key, u64>` geht beim Überschreiben die ältere Sequenz verloren; `forget_range` des jüngeren Commits erzeugte dann einen False Negative (`INV-MVCC-SSI-1`). Die bisherige Rekonstruktion durchsuchte ältere Buckets linear (`crates/contextra-mvcc/src/ssi.rs:424-439` am `HEAD e0888142e`; `D-40` verbietet Historien-Scans). Test `forget_range_keeps_older_commit_of_same_key`, `tests/ssi_forget_oracle.rs`.
- **Normänderung:** `exact: BTreeMap<Bytes, VecDeque<u64>>` (alle ungeprunten Sequenzen je Key), Index `by_seq: BTreeMap<u64, Vec<Bytes>>`, `coarse_by_seq: BTreeMap<u64, {seq_lo, Vec<Bytes>}>`. Die Kapazität zählt `(Key, Sequenz)`-Paare plus Präfixe. `forget_range` und Prune bleiben `O(R · log K)`.

**Abgelöste Alt-Einträge (`SUPERSEDED`):** `ADR A–G` (Compliance-/Regulated-Teile), `D-01` (`Regulated`-Teil), `D-05` (Compliance/`mlock`-Teil), `D-16`, `D-23` (`MediaResidue`/`StoreLedger`), `D-24`, `D-25`, `DeletionProof`, `MediaScrub`, `E-32`, `E-34…E-42`. **Präzisiert/Integriert:** `D-01` (`delete` = Retire, `erase(Purged)` = G3 auf Dateisystemebene), `D-02…D-04`, `D-06…D-15`, `D-17`, `D-18`, `D-19` (`ResolvedScope`-Migration ohne Alt-`Purger`), `D-20…D-22`, `D-26` (abgeschlossen als Dauerlösung Option B), `E-34` (Erratum zur Löschkette), `E-FSYNC-1` (in R-4).

---

## Anhang B – Zusammenfassung der Revisionen v2.0 → v3.2

1. **Strategische Schärfung:** Konsequenter Zuschnitt auf schnelles, ressourcensparendes LLM-RAG mit ehrlicher, schlanker Löschkette statt Behörden-Compliance-Mantel; gezielter Abbau von totem/redundantem Code über `ingest`, Compliance-`erasure`/`crypto`, `graph`, `vector`, `durable-fs`, `rank` und `db` bei Erhalt des bereits weit umgesetzten Store-/Engine-Löschkerns (`E-34`).
2. **Null offene Designfragen:** Jede zuvor offene Wahl ist konkret festgelegt — Hash-Sharding + 16-Way-Merge in `MemTable`, `WAL_V4_HEADER` (`MFW4`), `KvPair = (Bytes, Bytes)`, `size_of::<ContextraError>() <= 24` via `Box<str>`, handgeschriebene LE-Codecs (`CTM2`/`CTF2`/`CGE3`) mit 0.1.0-Format-Cut statt `bincode`, `SieveCacheBackend` statt `lru`, `BTreeMap` statt `scc`, kanonischer `TenantId(1)`-Keyspace, gewichtetes RRF (`1.0/0.65/0.35`) und exakte Lock-Rangordnung (`100`…`950`).
3. **Vollständige Supply-Chain-Sanierung:** Alle 8 Advisories aus `cargo audit`/`cargo deny` (`curve25519-dalek`, `lru`, `scc`, `bincode`, `fxhash`, `instant`, `tokio`, `rustix`) werden ohne `ignore`-Ausnahmen an der Wurzel beseitigt.
