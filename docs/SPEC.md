# Contextra – Master-Spezifikation (v7.0)

*Stand: 2026-12-14 · Code-Basis: `HEAD 514dd2537bc1` · Entscheidungsregister: [`docs/ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) (Rev. 15, `D-01`…`D-179`)*

> **Evidenz-Legende (verbindlich in allen Dokumenten):**
> - **Verifiziert:** Kompiliert und durch echten Test-/Werkzeuglauf belegt.
> - **Statisch geprüft:** Direkt im Quelltext gelesen, nicht laufzeitgetestet.
> - **Soll / Ziel:** Verbindliches Zielverhalten vor/für 1.0, noch nicht (vollständig) im Code umgesetzt.
> - **Ungeprüft:** Nicht auf dieser Umgebung gelaufen (z. B. Windows-/macOS-Runner, R1-Referenzhost-Benchmarks, Nightly-Loom/Miri).

---

## 1. Quellen und Rangfolge (`D-179`)

Contextra nutzt eine schlanke **3-Schichten-Dokumentation**. Bei Widerspruch gewinnt die niedrigere Rangzahl:

1. **`docs/SPEC.md`** (diese Datei) — einziger stabiler Architektur-, Produkt- und Engineering-Vertrag.
2. **`docs/ENTSCHEIDUNGEN.md`** — aktiver Rang-2-Kontext ist ausschließlich [`docs/entscheidungen/11-neustart-entscheidungen.md`](entscheidungen/11-neustart-entscheidungen.md) (`D-171`…`D-179`); Teile `01`–`10` sind historisches, unveränderliches Herleitungs-Archiv (`D-xx`, `E-xx`, `W-xx`) und überschreiben `docs/SPEC.md` v7.0 nie.
3. **`capabilities.toml`** — Ringe, Reifegrade und erlaubte Kanten (`may_depend_on`), geprüft durch `tests/arch`.
4. **`BACKLOG.md`** — einzige priorisierte Arbeitsliste (ersetzt alle archivierten Crate-`PLAN.md`, `HANDOFF.md` und das alte Fehlerinventar).
5. **Code am HEAD mit grünen Tests** sowie die automatisch generierte **`docs/WORKSPACE_MAP.md`**.
6. **Beschreibend:** `README.md` (Wurzel und je Crate), `CLAUDE.md`, `tools/README.md`.
7. **Informativ / Historisch:** `docs/archiv/`, `docs/research/` (Index [`docs/research/INDEX.md`](research/INDEX.md)), `evidence/`.

Generierte Detailberichte (z. B. Interface-Spezifikation, Coupling-Report) werden **nicht** eingecheckt, sondern nach `target/reports/` geschrieben (`D-119`).

---

## 2. Produktauftrag, Lieferform und Lizenz (`D-171`, `D-172`)

- **Auftrag (`D-153`, `D-171`):** Contextra ist eine lokale, eingebettete, crash-sichere Wissens- und Retrieval-Engine in Rust mit deutscher Volltextsuche, optionalen Vektoren und verifizierbarer physischer Löschung (`Purged`). Vollständig offline betreibbar.
- **Lieferform 1.0 (`D-171` — Soll / Ziel):**
  - **Kern:** B2B-OEM-Engine als Rust-Bibliothek (`contextra`, **Verifiziert** im Workspace) plus perspektivisch C-ABI und Python-/Node-Bindings (**Soll / Ziel**).
  - **Werkzeuge:** Schlankes Binary `contextra` (`contextra-cli`) mit CLI und lokalem Stdio-MCP-Server (`contextra-mcp`, **Verifiziert** im Workspace). Ein dünner, zustandsloser HTTP-/MCP-Wrapper ohne eigene Benutzerverwaltung ist nur optional für Pilot-Demos vorgesehen (**Soll / Ziel**).
- **Lizenzmodell (`D-172`):**
  - **Ist (Statisch geprüft):** `Cargo.toml` deklariert aktuell `MIT OR Apache-2.0`.
  - **Soll / Ziel vor 1.0:** Umstellung auf Dual-Licensing (**AGPLv3 + kommerzielle OEM-Lizenz**) vor Release 1.0.
- **Nicht-Ziele für 1.0 (`D-61`, `D-153`, `D-178`, `D-179`):** Eigene Benutzerverwaltung/Auth-Gateway, GUI (`contextra-gui` ist ausgelagert), `contextra-graph` im Standardbuild, `supersedes`-Dokumentketten, zeitliche Gültigkeit (`valid_from`/`valid_to`), Abstention (`E-A1`), Reranker im Default, eigene Modellinferenz (`contextra-infer-onnx` entfällt), Rechtsberatung.

---

## 3. Architektur, Ringe und Workspace-Topologie

Die verbindliche, automatisch aus `cargo metadata` erzeugte Übersicht aller 21 Workspace-Mitglieder (`16 default-members`), ihrer echten `[dependencies]` und Cargo-Features steht in **[`docs/WORKSPACE_MAP.md`](WORKSPACE_MAP.md)** (**Verifiziert**).

### 3.1 Ring-Modell (`capabilities.toml`, geprüft durch `tests/arch`)

Abhängigkeiten zeigen ausschließlich in denselben oder einen niedrigeren Ring. Ring 0 ist frei von `tokio` (in normalen `[dependencies]`). `unsafe` ist ausschließlich in den beiden Unsafe-Inseln erlaubt (`contextra-sys`, `contextra-simd`).

| Ring | Crates (Ist-Stand) | Rolle |
| --- | --- | --- |
| **Ring 0** | `contextra-types`, `contextra-ports`, `contextra-sys`, `contextra-simd`, `contextra-crypto`, `contextra-vector`, `contextra-text`, `contextra-graph` *(nicht Default-Member)* | Fundament, Typen, Ports, Unsafe-Inseln, Krypto, synchrone Indizes |
| **Ring 1** | `contextra-store`, `contextra-checkpoint` *(ruht im Produktpfad, `D-179`)* | Persistenz (LSM, `MFW5`-WAL, `CSG2`-Segmente, Aktor, Löschkern), Checkpoints |
| **Ring 2** | `contextra-infer-http` *(nicht Default-Member)*, `contextra-ingest` | Externe Adapter (HTTP-Embeddings) und Format-Extraktion / Chunker |
| **Ring 3** | `contextra-engine` | Collections, Dokumentmodell, `submit_commit`, `EngineApplier`, Hybrid-Suche, Packer, Löschkette |
| **Ring 4** | `contextra`, `contextra-mcp`, `contextra-cli` | Fassade & Composition Root (`contextra`), Stdio-MCP-Server, Binary `contextra` |
| **Tooling** | `contextra-testkit`, `contextra-arch-tests`, `contextra-e2e`, `contextra-bench`, `storebench` | Test-Harnesses, Architektur-Gates, E2E-Abnahme, Benchmarks |

### 3.2 Geplante Bereinigungen an Schnittstellen (`D-173`, `D-178` — Soll / Ziel)

- `TenantId::default()` in `contextra-types` entfernen (verhindert stilles `TenantId(0)` / `SYSTEM`).
- Ungenutzte async Traits `VectorIndex` und `TextIndex` in `contextra-ports` entfernen (0 Produktionsaufrufer).
- Dreifache `DistanceMetric` (`types`, `vector`, `simd`) kanonisch in `contextra-types` vereinen; `contextra-simd` behält einen kleinen internen Kernel-Selektor und bleibt frei von Workspace-Abhängigkeiten.

---

## 4. Engineering-Regeln (R-1 bis R-12)

- **R-1 Zero-Panic & kein stilles Verwerfen (`D-85`, `D-93`):**
  - Workspace-Lints verbieten `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock` (**Verifiziert** in `Cargo.toml`).
  - Verbindliches Zero-Panic-Gate auf Produktionscode: `cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` (**Verifiziert:** grün am HEAD).
  - Kein stilles Verwerfen (`Result::ok`, `unwrap_or_default` über `clippy.toml` eingeschränkt; `tests/arch` prüft `D-93`-Ausnahmekategorien).
- **R-2 Unsafe-Inseln & Geheimnisse (`E-57`):** `#![forbid(unsafe_code)]` überall außer `contextra-sys` und `contextra-simd`; jeder `unsafe`-Block trägt `// SAFETY:`. Schlüsseltypen implementieren weder `Clone`, `Default` noch `Serialize` und nur geschwärztes `Debug` (**Verifiziert** durch `tests/arch`).
- **R-3 Determinismus:** Zeit über `Clock`, Zufall über `Rng` (`OsRng` nur in Allowlist), keine `std::collections::HashMap`/`HashSet` in deterministischer Kernlogik (`BTreeMap`/`ahash`/`twox-hash`).
- **R-4 Durable Write (`D-84`, `D-109`):** Einziger Durable-Write-Pfad ist `contextra-sys` (`fsync`, `sync_dir` → `DirSyncStatus`, `write_atomic`, `DirLock`). Nach echtem `sync_*`-Fehler ist der Handle `Poisoned` (kein zweiter `fsync`). *(Hinweis: Am HEAD ist `tests/arch::d109_kein_sync_all_ausserhalb_sys` rot wegen 2 statt max. 1 `sync_all` in `crates/contextra-store/src/lsm/actor.rs` — siehe `BACKLOG.md` P0.)*
- **R-5 Lock-Ordnung (`D-112`):** Ring 0 ohne `tokio`, kein `.await` unter synchronem Lock. Store-Rangordnung (`store/src/lsm/lock_order.rs`, geprüft unter `debug_assertions`): `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`.
- **R-6 Fehlerdesign (`D-110`):** `size_of::<ContextraError>() <= 24`, neue Varianten nur am Ende, vollständiges Mapping auf `ErrorClass`.
- **R-7 Supply Chain:** `cargo deny check` als Gate. **Ist (Verifiziert):** `deny.toml` enthält aktuell `RUSTSEC-2025-0141` (`bincode`), zwei veraltete `tokio`-Wrapper (`contextra-graph`, `contextra-rank`), einen `bans`-Verstoß und einen `licenses`-Verstoß (`bzip2-1.0.6` via `libbz2-rs-sys` ← `zip` in `contextra-ingest` dev-dep) — siehe `BACKLOG.md` P0. **Soll / Ziel:** 0 offene Advisory-/Lizenz-/Ban-Verstöße vor 1.0.
- **R-8 Prüfsummen:** CRC-32 IEEE (`crc32fast`) für Frames/Blöcke/Header, BLAKE3 für Inhalts-Hashes/Integrität, XXH3 für nicht-kryptografische Hot-Path-Hashes.
- **R-9 Build-Profile:** `[profile.release]` und `[profile.bench]` setzen `overflow-checks = true` (**Verifiziert** in `Cargo.toml`).
- **R-10 I/O-Fehlerpfade (`D-56`, `D-176`):**
  - `fsync`-EIO im WAL ⇒ Batch `DurabilityOutcomeUnknown`, Store `Poisoned`, kein Retry (**Verifiziert** durch `fault`-Tests).
  - ENOSPC bei Flush/Compaction ⇒ `ReadOnlyDegraded`, Reads und `erase` bleiben möglich (**Verifiziert** durch `fault::v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work`).
  - ENOSPC beim WAL-Anhang (`D-176`): **Ist (mit `LsmConfig::erase_reserve_bytes > 0`, im Produkt-Binary an):** Der Writer füllt das WAL vor jeder Zustandsänderung vor; bei ENOSPC wird `RESERVE` freigegeben, der Write mit `Rejected(ReadOnlyDegraded)` abgelehnt, Löschungen laufen weiter, die Rückkehr legt `RESERVE` neu an (**Verifiziert** durch `CrashVfs`-Tests `wal_reserve`). **Ohne Reserve (Default `0`)** bleibt es bei `Poisoned` (Neustart nötig). Schreibt das Dateisystem schon beim Überschreiben belegter Blöcke ENOSPC (Copy-on-Write), bleibt es ebenfalls `Poisoned`.
- **R-11 Abnahme gegen das Produkt:** E2E-Tests (`tests/e2e --features acceptance`) gegen das Release-Binary ohne Testfeatures.
- **R-12 Rot-Probe je Gate:** Jedes neue Gate wird einmal absichtlich rot geprüft.

---

## 5. Daten-, Speicher- und Löschmodell

### 5.1 Persistenz & Format (`D-66`…`D-70`, `D-174`, `D-175`)

- **Commit- und Sichtbarkeitsmodell (Verifiziert / Statisch geprüft):** `contextra-engine` schreibt ausschließlich über `LsmStorage::submit_commit` (kein `begin_transaction` mehr in `crates/contextra-engine/src/`). Ein Commit = ein `MFW5`-WAL-Frame mit atomarer `CommitSeq`, dichtem `ChunkSlot(u32)` je `(TenantId, CollectionId, GenerationId)`, `VisTable` (`ins_seq`/`ret_seq`) und `CSG2`-Segmenten.
- **Speicherformat (`D-175`):**
  - **Ist (Verifiziert):** `STORE_FORMAT = 8` (`crates/contextra-store/src/manifest/core.rs:28`); Altbestände werden rein lesend mit `UnsupportedStoreVersion` abgelehnt.
  - **Formatübersicht `STORE_FORMAT = 8` (Statisch geprüft):**
    - `MFW5` (WAL v1, `wal/mfw5.rs`, `lsm/actor.rs`): 24-B-Header, Sync `0xC7F5_A5C7`, 1-MiB-Null-Vorabfüllung (`sync_data` im vorabgefüllten Bereich, `sync_all` bei Wachstum); Recovery unterscheidet `CleanEof`, `Torn` (Trunkierung), `Ambiguous` (`WalTailPolicy`: `Fail` / `Quarantine`) und `Corrupt` (`WalCorruption`).
    - `ACT6` (`lsm/catalog_state.rs`): CRC-32-geprüfter Aktor-Snapshot (`actor_state-*.bin`), versiegelt als `CSB1`.
    - `CSG2` v2 (`csg2.rs`): Segmentformat für `Vector`/`Text`/`Vis` (64-B-Header, `CSGE`-Ende, AEAD-Flag, feste Vektor-Layouts); `VSEG` ist aus `contextra-store` entfernt (nur noch lokal in `contextra-vector`).
    - `CSB1` (`sealed_blob.rs`): 33-B-Header + AES-256-GCM-SIV mit HKDF-Subkey je `BlobClass` (`ActorState`, `TimeIndex`).
    - SSTable V5 (`sstable/builder.rs`): 55-B-Trailer (`SSTABLE_MAGIC_MFSX`) mit `bloom_hash_id` (`Xxh3_128` Default, `Blake3Legacy`).
    - Schlüssel & Dauerhaftigkeit: `keys.hdr` (`CKH1`, Argon2id-KEK-gewrapptes Store-DEK, `contextra-crypto`), `install.key` (32 Zufallsbytes für Context-Packer-Rahmung, `contextra-engine`), `DurabilityMode` (`Synced` Default, `Buffered`, `MemoryOnly`), `erase_reserve_bytes` (`LsmConfig`-Default `0`, CLI/MCP aktivieren `with_erase_reserve(true)`).
    - API-Suchgrenze: Vertragswert `MAX_SEARCH_K = 1_000` (`contextra-types`); interne Kandidaten-Obergrenzen in `contextra-text`/`contextra-vector` tragen `LOCAL_MAX_SEARCH_K = 10_000`.
  - **Soll / Ziel:** Ab 1.0 gilt Migrationspflicht für nachfolgende Formatversionen.
- **Mandanten & Verschlüsselung (`D-173`):** Schlüsselraum bleibt unter `t:{tenant}:…`. In 1.0 gibt es genau **einen** Store-DEK (`keys.hdr`); harte kryptografische Mandantentrennung erfolgt durch ein eigenes Store-Verzeichnis je Mandant.
- **Lesepfad (`D-174`):**
  - **Ist (Verifiziert):** `contextra-vector` nutzt `mmap` als Default-Feature (`default = ["mmap"]`).
  - **Soll / Ziel für 1.0:** `pread` + budgetierter S3-FIFO-Block-Cache als einziger Standard-Lesepfad; `mmap` aus dem Default entfernen (verhindert Windows-Unlink-Fehler bei `erase`, `SIGBUS` und ungezähltes RSS).

### 5.2 Löschsemantik & Garantiegrenze (`D-01`, `D-34`, `D-101`, `D-158`)

1. **`delete` (Retire):** Blendet ab `CommitSeq` logisch aus allen Suchwegen aus; Bytes bleiben bis `erase`/`compact` vorhanden.
2. **`erase` G1 (`gated`):** Sofortige logische Unsichtbarkeit über alle Lesewege.
3. **`erase` G3 (`purged`/`sealed`):** Physische Entfernung aus aktiven Contextra-Dateien im `data_dir` (MemTables, SSTables, WAL-Segmente, Vektor-/Text-Segmente, HNSW-Snapshot). Kann `Purged` nicht erreicht werden, wird ein Fehler (`DurabilityOutcomeUnknown` / `Degraded`) gemeldet — nie stiller Erfolg.
4. **CLI `contextra delete` & `contextra verify-erased` (Verifiziert durch `ps_loeschen` & `verify_erased`):** Physisches Löschen mit Nachweis (`--report`, ohne Klartext) und byteweisem Plattenscan (`verify-erased`, Exit `7` bei Funden, Exit `0` bei 0 Treffern).
5. **Garantiegrenze (verbindlich für alle Produkttexte, `D-101`):** Die Garantie gilt ausschließlich für aktive Dateien in `data_dir`. **Nicht erfasst** sind Dateisystem-Journals, CoW-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-Wear-Leveling/Flash-Reste, Swap, Core-Dumps, Prozessspeicher bis zur Freigabe, externe Backups/Checkpoints und Caches externer Inferenzdienste. Unzulässige Löschversprechen werden durch das Sprachgate in `tools/docs_consistency.py` (`K7`) blockiert.

---

## 6. Suche, Ingest, CLI und MCP

### 6.1 Suche, Chunker & Prompt-Injection (`D-156`, `D-157`, `D-159`, `D-177`)

- **Sucheinheit:** Der Chunk (mit Quelle, Abschnittspfad, Chunk-Index, optional PDF-Seite); einziger Chunker ist `contextra-ingest` (**Statisch geprüft**).
- **Volltext & Deutsch:** `contextra-text` mit deutschem Analyzer (Faltung `ß`→`ss`, Umlaute, Komposita-Zerlegung, BM25).
- **Vektoren:** Optional über `contextra-infer-http` (Feature `http-embeddings` in `contextra`, Ollama/OpenAI-kompatibel); ohne Embedder läuft BM25-only degradiert weiter (**Verifiziert** durch `--no-default-features`-Build).
- **Prompt-Injection-Rahmung (`D-177` — Statisch geprüft / Soll):** Inhaltsgebundene `install.key`-Marke `hex16(BLAKE3-keyed(install_key, Blocktext))` im Kontext-Packer (`recall`) für stabiles LLM-Präfix-Caching; Treffer gelten stets als untrusted Daten; Schreib-/Lösch-Tools im MCP-Server sind standardmäßig aus.

### 6.2 Tatsächliche CLI- und MCP-Oberfläche am HEAD (Statisch geprüft)

- **CLI (`crates/contextra-cli/src/lib.rs` `Command`):** `mcp`, `ingest`, `search`, `delete`, `verify-erased`, `--help`, `--version`.
  - *(Geplante, noch nicht implementierte Befehle wie `doctor`, `wal inspect|repair`, `reembed`, `backup|restore`, `eval`, `ingest-worker` sind **Soll / Ziel** und im `BACKLOG.md` geführt.)*
- **MCP (`crates/contextra-mcp/src/server_dispatch.rs` — 12 Tools):**
  - Lesen (Default): `contextra_search`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_erase_status`, `contextra_erase_dry_run`.
  - Schreiben (`--allow-write`): `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`.
  - Löschen (`--allow-erase` + `confirm: true`): `contextra_erase`.
  - *(Geplante, noch nicht registrierte Tools wie `contextra_recall` und `contextra_compact` sind **Soll / Ziel**.)*
- **Rust-Fassade (`crates/contextra/src/lib.rs` — 12 `pub fn` + Re-Export `verify_erased`):** `builder`, `open`, `tenant`, `provider`, `create_collection`, `collection`, `collections`, `ingest_path`, `search_text`, `delete_source`, `purge`, `verify_erased`, `close`.

---

## 7. Plattformen, Ressourcenziele und Verifikation (`D-179`)

- **Plattformen (`D-179`):** Linux (`x86_64`/`aarch64`) und Windows (`x86_64`) als Pflichtpfad vor 1.0, macOS nachziehen. **Ungeprüft:** Windows- und macOS-CI-Runner laufen aktuell mit `continue-on-error` (`.github/workflows/ci.yml`).
- **Ressourcen- und Latenzzielwerte auf Referenzhost R1 (4C/8T, 8–9,6 GiB RAM, ext4 — alles Soll / Ziel, Ungeprüft auf R1):**
  - RSS bei 100.000 Chunks × 384 d: Pflicht ≤ 1 GiB, Ziel ≤ 512 MiB.
  - Kaltstart bis erste Suche (100k Chunks): Pflicht ≤ 5 s, Ziel ≤ 2 s.
  - BM25-Suche (100k Chunks): p50 ≤ 10 ms, p95 ≤ 30 ms.
  - Median-Nutzlast Top-1-Treffer < 2 KB.
- **Qualitäts- und Durability-Gates (Soll / Ziel, `D-153`, `D-179`):** Retrieval-Recall ≥ 0,95 auf realer deutscher Prüf-Fixture (≥ 50 Fragen, Komposita/Umlaute); ≤ 1 `fsync` je Commit-Stapel im Gruppen-Commit.
- **CI-Gates (`.github/workflows/ci.yml`):** `fmt`, `clippy --all-targets`, Zero-Panic-`clippy --lib --bins`, `cargo test --workspace --locked`, `contextra-store --features fault-injection`, `contextra-arch-tests`, `cargo deny check`, `tools/erasure_gates.py`, `tools/check_no_global_faults.py`, `tools/check_git_hygiene.sh`, `tools/bench_inventory_gate.py`, `tools/docs_consistency.py`, `tools/check_release_without_fault_code.sh`, `contextra-simd --features simd-avx512`, `tests/e2e --features acceptance`.
  - *(Hinweis: Der CI-Job `graph-feature-matrix` ruft aktuell `cargo check -p contextra-engine --features graph` auf, obwohl `contextra-engine` kein Feature `graph` hat — siehe `BACKLOG.md` P0.)*
