<!-- Teil von docs/SPEC.md (MSA v6.0). Index: docs/SPEC.md. Nur diesen Teil lesen. -->
# SPEC Teil 2: Architektur und Engineering-Regeln

## 3. Ziel-Architektur

### 3.1 Crate-Karte (`D-108`, `D-114`, Dispositionen `D-126`…`D-148`)

Ring 0 ist frei von `tokio`. `[dev-dependencies]` dürfen `contextra-testkit` und niedrigere Ringe nutzen. Klassen: **A** austauschbarer Baustein, **B** Fundament mit Format- oder Typvertrag, **C** Komposition, **T** Test und Messung. „Kanten HEAD“ = interne `[dependencies]` laut `Cargo.toml` am `HEAD ec076072c` (opt. = hinter Feature); „Zielkanten“ nach Abschluss der genannten WP (Soll-Diff für `capabilities.toml`: Register Teil 9). Status nach `D-107`: **E** entschieden · **C** Zielbild im Code · **T** durch Test belegt · **M** durch Messung belegt (`✔` ja, `◐` teilweise, `✗` nein, `–` nicht anwendbar). Umsetzung je Crate: `PLAN.md` im Crate-Verzeichnis.

| Crate | Ring/Klasse | Zweck | Kanten HEAD | Zielkanten | Disposition | E | C | T | M | Erstes WP |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `contextra-types` | 0/B | Grundtypen (`CommitSeq`, `ChunkSlot`, `GenerationId`, `CollectionId`, `CollectionName`, `DocId`, `ProvenanceRecord`), `ContextraError` ≤ 24 B, `ErrorClass` | – | – | umbauen (`D-126`) | ✔ | ◐ | ✔ | – | `F1.3` |
| `contextra-ports` | 0/B | Traits: synchron für Speicher/Index (`Clock`, `Rng`, `Vfs`, `StorageEngine`, `CommitApplier`), `async fn` für Netz (`EmbeddingProvider`, `Reranker`) | `types` | `types` | umbauen (`D-127`) | ✔ | ◐ | ◐ | – | `V3E` |
| `contextra-sync` | 0/A | Sync-Fassade (`parking_lot` / `cfg(contextra_loom)`) | – | entfällt | verschmolzen in `store` (`D-128`, erledigt) | ✔ | ✔ | ✔ | – | `V3R` |
| `contextra-sys` | 0/A | Einziger Durable-Write-Pfad: `fsync`, `sync_dir`/`DirSyncStatus`, `write_atomic`, `DirLock`, `mmap`, `FsClass`, Windows-ACL | – | – | behalten (`D-129`) | ✔ | ◐ | ◐ | ◐ | `F1.3` |
| `contextra-simd` | 0/A | Distanz-Kernels (AVX2, NEON; AVX-512 hinter Feature, Default aus) | `types` (opt.) | `types` (opt.) | behalten (`D-130`) | ✔ | ✔ | ✔ | ◐ | `F1.3` |
| `contextra-crypto` | 0/A | `KeyManager` (Argon2id, HKDF), `MFW5`-AEAD, `ledger_mac`, `install_key` | `ports`, `types` | `ports`, `types` | umbauen (`D-131`) | ✔ | ◐ | ◐ | ✗ | `F1.6` |
| `contextra-vector` | 0/A | Flat-Scan (Grundpfad) + HNSW (Beschleuniger), SQ8, ACORN mit exaktem Rückfall, Segmente per `mmap` | `simd`, `ports`/`sys`/`types` (opt.) | `simd`, `ports`, `sys`, `types` | umbauen (`D-132`) | ✔ | ◐ | ◐ | ◐ | `V1` |
| `contextra-text` | 0/A | BM25/WAND, BM25F mit `heading_path`, deutscher Analyzer, Statistik über `allowed` | `ports`/`types` (opt.) | `ports`, `types` | umbauen (`D-133`) | ✔ | ◐ | ◐ | ◐ | `F2.4` |
| `contextra-graph` | 0/A | CSR-Graph, PPR | `ports`/`types` (opt.) | unverändert | zurückstellen nach 1.0 (`D-134`) | ✔ | ◐ | ◐ | ◐ | `F1.7` |
| `contextra-rank` | 0/A | RRF, Top-k | – | entfällt | verschmolzen in `engine` (`D-135`, erledigt) | ✔ | ✔ | ✔ | ◐ | `V1` |
| `contextra-store` | 1/B | LSM, `MFW5`-WAL, WAL-Writer-Aktor, `CatalogState`, `VisTable`, `txn/`, Löschkern, `store_format` 6 | `crypto`, `ports`, `sys`, `types` | `crypto`, `ports`, `sys`, `types` | umbauen (`D-136`) | ✔ | ◐ | ◐ | ◐ | `V3E` |
| `contextra-checkpoint` | 1/B | Sicherung und Wiederherstellung mit Index-Neuaufbau | `ports`, `types` | `ports`, `sys`, `types` | umbauen (`D-137`) | ✔ | ◐ | ◐ | ✗ | `F1.5` |
| `contextra-infer-http` | 2/A | Embedding über Ollama/OpenAI-kompatibel, Provider-Fabrik, Fingerprint, degradierter Modus; Rerank hinter Feature | `ports`/`types` (opt.) | `ports`, `types` | umbauen (`D-138`) | ✔ | ◐ | ◐ | ✗ | `F0.2` |
| `contextra-ingest` | 2/A | Format-Extraktion (Text, PDF, DOCX, E-Mail), Normalisierung, einziger Chunker, Worker-Protokoll | – (kein Member, baut nicht) | `types` | umbauen und aufnehmen (`D-139`) | ✔ | ✗ | ✗ | ✗ | `F0.6` |
| `contextra-engine` | 3/C | Collections, Dokumentmodell, Commit über `submit_commit`, `CommitApplier`-Sichten, Hybrid-Suche mit `QueryScope`, Fusion, Kontext-Packer, Löschkette | `checkpoint`, `crypto`, `graph`, `ports`, `store`, `text`, `types`, `vector` | `checkpoint`, `crypto`, `graph` (opt.), `ports`, `store`, `text`, `types`, `vector` | umbauen (`D-140`) | ✔ | ◐ | ◐ | ✗ | `V3E` |
| `contextra` | 4/C | Fassade (≤ 20 `pub fn`), `ContextraBuilder`, Composition Root | `engine`, `ports`, `types` | `engine`, `ports`, `types`, `infer-http` (opt.), `ingest` (opt.) | umbauen (`D-141`) | ✔ | ◐ | ◐ | – | `F0.2` |
| `contextra-mcp` | 4/C | MCP über Stdio, drei Rechte-Stufen (§8.8) | `contextra`, `ports`, `types` | `contextra`, `types` | umbauen (`D-142`) | ✔ | ◐ | ◐ | – | `F1.8` |
| `contextra-cli` | 4/C | Binary `contextra` (CLI, `mcp`, `ingest-worker`) | `contextra`, `infer-http`, `mcp`, `ports` | `contextra`, `mcp` | ausbauen (`D-143`) | ✔ | ◐ | ✗ | – | `F0.4` |
| `contextra-gui` | 4/C | Lokale Oberfläche (§8.10) | `contextra`, `types` | kein Member | zurückgestellt nach 1.0 (`D-144`, erledigt) | ✔ | ✔ | ◐ | – | `F1.9` |
| `contextra-testkit` | T | Mocks, `CrashVfs`, `FaultVfs`, Referenzmodell, Crash-Matrix, Port-Vertragstests | `ports`, `types` | `ports`, `types` | behalten (`D-145`) | ✔ | ✔ | ✔ | – | `V0` |
| `contextra-bench` | T | Mikro-, `redb`- und End-to-End-Benchmarks, Experimente `E-*` | `engine`, `ports`, `store`, `text`, `types`, `vector` | ohne `rank` | behalten (`D-148`) | ✔ | ✔ | ◐ | ◐ | `V1` |
| `tests/arch` | T | Architektur-, Unsafe-, Kanten-, `D-93`-, `D-94`-Gates | – | – | behalten (`D-146`) | ✔ | ✔ | ✔ | – | `V0` |
| `tests/e2e` | T | Produkt-Abnahme `E2E-0`…`E2E-3` gegen das Release-Binary | – | – | behalten (`D-147`) | ✔ | ✔ | ✗ | – | `F0.4` |

**Nach 1.0 (je mit §3.3):** `contextra-py` (PyO3, nach API-Freeze), `privacy-lite`, `graph` als Default, `gui`, weitere Ingest-Formate, Sandbox für den Ingest-Worker.

**Rev. 14 (`D-155`, `D-156`, `D-160`, `D-163`, `D-165`).** `engine` → `text` ist Zielkante und wird Pflicht (Phase 2); `contextra` → `ingest` kommt in Phase 3. `contextra-store` ist eingefroren (nur Fehlerbehebung). `contextra-graph` und `contextra-checkpoint` gehören nicht zum Standardbuild, `contextra-gui` wird aus dem Repository ausgelagert. `contextra-mcp` und `contextra-cli` gehören in die `default-members`. Reifegrade (PS §8.3): `checkpoint` alpha, `graph` deferred, `bench` alpha, `contextra`, `sys`, `types`, `testkit` beta. Die Übernahme in `capabilities.toml` braucht eine Freigabe.

### 3.2 Rückbau (`D-109`, `D-115`)

| Rückbau | WP | Entscheidung |
| --- | --- | --- |
| `contextra-rank` → `engine/src/search/fusion/`; `ProvenanceRecord` → `types` | `V1` | `D-77`, `D-135` |
| `contextra-sync` → `store/src/sync.rs`; Observer-Testreste (`ST-23`) | `V3R` | `D-82`, `D-128`, `D-136` |
| Engine-Altschreibpfad `engine/src/transaction/` | `V3E` | `D-118`, `D-140` |
| `vector/src/persistence/durable.rs` → `contextra-sys/src/durable.rs` | erledigt (HEAD) | `D-84`, `D-129`, `W-130` |
| `checkpoint/src/hardlink_cloner.rs`, Testartefakte im Crate-Wurzelverzeichnis | `F1.5` | `D-137` |
| Fremdmodule: `engine` (`chunker/`, `extraction/`, `decay_controller.rs`, `orchestration/`), `infer-http` (`query_rewriter`, `importance`, `context_prefixer`), `mcp` (`forget`, `cloud_query`, `consolidate`, `python/`) | `F1.8` | `D-138`, `D-140`, `D-142` |
| `graph`: `community/`, `percolation`, `path_rag`, `hyperedge`, `cascade` | `F1.7` | `D-134` |
| `vector`: `partial_rebuild.rs`, `compat/` | `F3.4` | `D-122`, `D-132` |
| `bincode` in `types`, `text`, `graph`; `sha2` in `types`; Feature `docid-128` | `F1.5` | `D-126`, `D-133` |
| `contextra-gui` aus dem Workspace | `F1.9` | `D-144` |
| `crypto`: `WalHmac` | `F1.6` | `D-131` |

### 3.3 Aufnahmekriterien für neue oder zurückgeholte Crates

Ein Crate wird nur Workspace-Member, wenn im selben PR: (1) `capabilities.toml` und §3.1 synchron sind; (2) jeder Parser fremder Daten ein Fuzz-Target hat, das in CI baut; (3) mindestens ein Benchmark mit Schwelle aus §10 existiert; (4) CI auf Linux, macOS und Windows grün ist; (5) optionale Abhängigkeiten hinter Features liegen; (6) eine Zeilenobergrenze im PR begründet ist; (7) eine `PLAN.md` mit den 15 Pflichtüberschriften existiert (`D-106`); (8) das Crate Workspace-Member ist und mit `--locked` baut (`D-108`).

**Befristete Ausnahme (`E-47`, beendet durch `D-144`).** `contextra-cli` ist Member, obwohl (3) Benchmark und (4) CI auf drei OS fehlen; beides ist Abnahmebedingung für `F0.4`/`F0.5`. `contextra-gui` verlässt in `F1.9` den Workspace.

### 3.4 Archiv (Commit `b0ec208dc`, 10.11.2026)

Das frühere Verzeichnis `crates/archive/` ist gelöscht und über Git abrufbar (`D-62`). Ein eigenes Extrakt-Dokument gibt es nicht (`D-119`). Übernahmen:

| Archiv-Quelle (`b0ec208dc:crates/…`) | Übernahme nach | WP |
| --- | --- | --- |
| `contextra-ingest/src/{limits,ir,extractor,registry,pipeline,detect}`, `formats/text`, `chunking/prose` | `contextra-ingest` | `F0.6`, `F0.4` |
| `contextra-ingest/src/{safe,formats/{pdf,docx,email},chunking/{paged,email}}`, Tests, Fuzz | `contextra-ingest` | `F2.1` |
| `contextra-privacy/src/entity_recognizer.rs` (nur Erkenner) | `contextra-ingest` Feature `pii` | `F2.1` |
| `contextra-durable-fs/src/lib.rs:50-110` (`FsClass`, Cloud-Sync-Pfade) | `contextra-sys` | `F1.3` |
| alle übrigen Crates | – | nicht übernommen (`D-61`, `D-64`) |

---

## 4. Engineering-Regeln (R-1 bis R-12)

- **R-1 Zero-Panic & Lints.** Workspace-Lints (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock` = `deny`) bleiben. Verbindliches Compiler-Gate (`D-85`): `cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` (`-F`/`--forbid` lehnt jedes `#[allow(...)]` im Produktionscode per `E0453` ab und ersetzt Python-Panic-Scanner sowie `.panic-baseline.json`). Die letzten Produktions-`.expect()` in `crates/contextra-graph/src/csr/inner/cow.rs` entfallen. **Kein stilles Verwerfen (`D-93`):** Zweites Gate auf demselben Umfang: `cargo clippy --workspace --lib --bins --locked -- -D clippy::let_underscore_must_use -D clippy::disallowed_methods -F clippy::let_underscore_future`. `clippy.toml` verbietet zusätzlich `core::result::Result::ok` und `core::result::Result::unwrap_or_default`. Ausnahmen nur als `#[expect(<lint>, reason = "D-93/<kategorie>: <grund>")]` mit Kategorie aus der geschlossenen Liste in `D-93`. `tests/arch` prüft die Kategorie und eine Obergrenze je Crate, die nur sinken darf.
- **R-2 Unsafe-Inseln und Geheimnisse.** `#![forbid(unsafe_code)]` außer in `contextra-sys` und `contextra-simd`; jeder Block mit `// SAFETY:`. Typen mit Schlüsselmaterial (`KeyManager`, Teilschlüssel, DEK/KEK nach `D-63`) implementieren weder `Clone`, `Default` noch `Serialize` und nur ein geschwärztes `Debug`; `tests/arch` prüft das per Typliste (`E-57`).
- **R-3 Determinismus.** Zeit über `Clock`, Zufall über `Rng`, keine `std::collections::HashMap`/`HashSet` in Entscheidungslogik; persistente Strukturen `BTreeMap`/`BTreeSet`.
- **R-4 Durable Write (`INV-FSYNC-1`, präzisiert `D-84`).** `DirLock` über `File::try_lock` ohne Unlink-on-Drop; `write_atomic` mit `.{ziel}.{pid}.{counter}.tmp`; nach fehlgeschlagenem `sync_all`/`sync_data`/`sync_dir` (echter I/O-Fehler `Err`) ist der Handle vergiftet (`ContextraError::Poisoned`), **kein** zweiter `fsync`. `contextra_sys::sync_dir` liefert `Result<DirSyncStatus>` (`Synced | UnsupportedOnPlatform`): Windows liefert `Ok(DirSyncStatus::UnsupportedOnPlatform)` zusammen mit `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)` und setzt `Health.dir_sync = Unproven`, vergiftet den Store aber **nicht**. `ContextraError::DirSyncUnavailable` wird nur bei expliziter Strikt-Anforderung (`require_proven_dir_sync = true`) zurückgegeben.
- **R-5 Lock-Ordnung (`D-112`).** Ring 0 ohne `tokio`; kein `.await` unter synchronem Lock. Store-Rangordnung (Quelle `store/src/lsm/lock_order.rs`, unter `debug_assertions` geprüft): `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`. Ein neuer Lock bekommt im selben PR einen Rang in Datei und SPEC. Locks aus `D-55` (`BudgetLedger`) sind lock-frei (`AtomicU64`).
- **R-6 Fehlerdesign.** `const _: () = assert!(size_of::<ContextraError>() <= 24);`. Neue Varianten am Ende: `Poisoned { reason: Box<str> }`, `DurabilityOutcomeUnknown { reason: Box<str> }`, `DirSyncUnavailable { path: Box<str> }`, **`Overloaded { retry_after_ms: u32 }`**, **`ReadOnlyDegraded`**, **`ModelMismatch(Box<ModelMismatchDetail>)`**, **`UnsupportedFilesystem { class: FsClass }`**, **`UnsupportedStoreVersion { found: Box<str> }`**, **`WalTailAmbiguous(Box<WalTailAmbiguousDetail>)`**, **`WalApplyFailed { seq: u64 }`**, **`SnapshotExpired { seq: u64 }`** (`D-55`, `D-48`, `D-57`, `D-81`, `D-90`, `D-92`, `D-103`). `NeedsMigration` entfällt (`D-92`, nie im Code). Jede Variante hat eine Klasse über `ContextraError::class() -> ErrorClass` (vollständiges `match`, `D-110`).
- **R-7 Supply Chain.** 0 Advisory-Ausnahmen ab `F1.5` (`bincode` in `types` und `text` entfernt, in `graph` hinter Feature / in `F3.7` ersetzt; `deny.toml` `advisories.ignore = []` mit CI-Ablaufdatum-Check für befristete Alt-Einträge); kein `bincode`, `flatbuffers`, `sled`, `scc`, `lru`, `ed25519-dalek`. Neue schwere Abhängigkeiten (Parser, `reqwest`) nur hinter Features in Ring 2.
- **R-8 Prüfsummen.** CRC-32 IEEE (`crc32fast`) für Frames, Blöcke, Header; BLAKE3 für Vollintegrität und Inhalts-Hashes (`content_hash`, `D-51`); XXH3 nur für nicht-kryptografische Hot-Path-Hashes (`D-41`).
- **R-9 Build-Profile.** `[profile.release]` `lto = "thin"`, `overflow-checks = true`; `[profile.bench]` erbt `overflow-checks = true` unverändert (`D-87`, identische Semantik wie Produktion); `[profile.release-dist]` `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`; Test-Binaries ≤ 8 je Crate.
- **R-10 Fehlerpfad bei I/O (`D-56`, `D-55`).** `fsync`-EIO im WAL ⇒ alle Commits des Batches `DurabilityOutcomeUnknown`, Engine `Poisoned`, kein Retry. ENOSPC bei Flush, Compaction oder WAL-Anhang ⇒ Job-Abbruch mit Aufräumen, Engine `ReadOnlyDegraded` (Reads laufen, Writes erhalten den Fehler, `erase` bleibt möglich). `erase` nutzt dann die Neuschreib-Reserve `RESERVE` (`erase_reserve_bytes` = 2 × `max_rewrite_file_bytes`, Default 128 MiB, beim Öffnen mit echten Nullbytes angelegt); reicht sie nicht, bleibt der Job `Pending { blocker: NoSpace }`, nie fälschlich `Sealed`. Auf Copy-on-Write-Dateisystemen ist die Reserve `Unproven` (`D-98`). CRC-Fehler mitten im Log ⇒ fail-stop mit `WalCorruption { segment, offset }`, keine stille Kürzung.
- **R-11 Abnahme gegen das Produkt.** Jedes Produktversprechen aus §1 hat einen Test gegen das Release-Binary ohne Testfeatures (§10.4). Tests mit Mock-Embedder ersetzen ihn nicht.
- **R-12 Rot-Probe je Gate.** Jedes neue Gate (Test, Bench-Schwelle, Lint-Skript) wird im PR einmal absichtlich gebrochen; der rote Lauf steht im PR-Bericht.

---
