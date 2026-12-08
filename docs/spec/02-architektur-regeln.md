<!-- Teil von docs/SPEC.md (MSA v4.4). Index: docs/SPEC.md. Nur diesen Teil lesen. -->
# SPEC Teil 2: Architektur und Engineering-Regeln

## 3. Ziel-Architektur

### 3.1 Crate-Karte

Ring 0 ist frei von `tokio`. `[dev-dependencies]` dürfen `contextra-testkit` und niedrigere Ringe nutzen. **Status** beschreibt den HEAD.

| Crate | Ring/Klasse | Zweck | Interne `[dependencies]` | Unsafe | Status |
| --- | --- | --- | --- | --- | --- |
| `contextra-types` | 0/B | Grundtypen (`CommitSeq`, `ChunkSlot`, `CollectionId`, `CollectionName`, `GenerationId`), `ContextraError` ≤ 24 B | – | nein | vorhanden |
| `contextra-ports` | 0/B | Traits (`Clock`, `Rng`, `Vfs`, `StorageEngine`, `CommitApplier`, `EmbeddingProvider`, `Erasure*`) | `types` | nein | vorhanden |
| `contextra-sync` | 0/A | Sync-Fassade (`parking_lot` / `cfg(contextra_loom)`) | – | nein | vorhanden |
| `contextra-sys` | 0/A | OS-Schicht: `mmap`, `DirLock`, `write_atomic`, `sync_dir`, `FsClass`, `PlatformCaps` | – | **Insel** | vorhanden |
| `contextra-simd` | 0/A | Distanz-Kernels (AVX2, AVX-512, NEON) mit NaN/Inf-Prüfung | `types` (opt.) | **Insel** | vorhanden |
| `contextra-crypto` | 0/A | `KeyManager` (Argon2id/HKDF/AES-256-GCM-SIV), `MFW5`-Frame-AEAD, `hkdf_expand`/`ledger_mac` | `ports`, `types` | nein | vorhanden |
| `contextra-vector` | 0/A | Flat-Scan (Grundpfad) + HNSW (Beschleuniger), SQ8, Vektorsegmente per `mmap`, ACORN (`D-70`) | `mvcc`, `ports`, `simd`, `sys`, `types` | nein | vorhanden; Flat-Pfad fehlt, Persistenz unverdrahtet (`A-14`, `A-16`) |
| `contextra-text` | 0/A | BM25/WAND, deutscher Analyzer, Delta-Postings, SIEVE-Cache | `ports`, `types` | nein | vorhanden |
| `contextra-graph` | 0/A | CSR-Graph, PPR, Hyperedges — **Feature `graph`, Default aus** (`D-58`) | `ports`, `types` | nein | vorhanden |
| `contextra-rank` | 0/A | Gewichtetes RRF, Top-k, `ProvenanceRecord` | `ports`, `types` | nein | vorhanden |
| `contextra-store` | 1/B | LSM, WAL, Manifest, SIEVE-Block-Cache, Löschkern, `txn/` (Pins, Staging-Puffer, SSI; aus `mvcc`) | `crypto`, `ports`, `sync`, `sys`, `types` | nein | vorhanden |
| `contextra-checkpoint` | 1/B | Backup und Restore mit Index-Rebuild-Vertrag | `ports`, `types` | nein | vorhanden |
| `contextra-ingest` | 2/A | **neu** (`D-50`): Format-Extraktion, Normalisierung, strukturbewusster Chunker | `types` | nein | im Workspace, noch ohne Aufrufer |
| `contextra-infer-http` | 2/A | **umbenannt aus `contextra-infer-ollama`** (`D-48`): Ollama- und OpenAI-kompatible Embedding-/Rerank-Endpunkte | `ports`, `types` | nein | vorhanden (OpenAI-Dialekt nur Embedding) |
| `contextra-infer-onnx` | 2/A | ~~Optional: In-Process-Embedding und Cross-Encoder~~ | – | – | **entfernt** (`E-52`) |
| `contextra-engine` | 3/C | Collections, Dokumentmodell, Batch-Commit, Sichtbarkeitstabelle, Hybrid-Suche, Kontext-Packer, Löschkette | `checkpoint`, `graph` (opt.), `mvcc`, `ports`, `rank`, `store`, `text`, `types`, `vector` | nein | vorhanden; `graph` am HEAD Pflicht (`A-17`, `D-73`) |
| `contextra` | 4/C | Öffentliche Fassade und Builder | `engine`, `ports`, `types` | nein | vorhanden; keine Kante mehr zu `contextra-db` (`E-51`) |
| `contextra-mcp` | 4/C | MCP-Protokoll und Tools (Bibliothek, Stdio, kein HTTP) | `contextra`, `ports`, `rank`, `types` | nein | vorhanden |
| `contextra-gui` | 4/C | **neu** (`D-65`): lokale Oberfläche (Bibliothek, §8.10); `eframe` nur hinter Feature `window` | `contextra`, `types` | nein | Grundgerüst, Alpha; zurückgestellt nach 1.0 (`D-85`, `E7`: keine Advisory-Ausnahme in `deny.toml`) |
| `contextra-cli` | 4/C | **neu** (`D-48`): Binary `contextra` mit `mcp`, `ingest`, `search`, `recall`, `delete`, `eval`, `doctor`, `backup`, `restore`, `reembed`, `ingest-worker`, `wal inspect\|repair` | `contextra`, `mcp`, `ingest`, `infer-http` (opt.), `gui` (opt.), `ports`, `types` | nein | Grundgerüst: `gui` (`D-65`), `mcp` |
| `contextra-testkit` | T | Mocks, `CrashVfs`, `FaultVfs`, Referenzmodell | `ports`, `types` | nein | vorhanden |
| `contextra-bench` | T | Mikro-, `redb`- und End-to-End-Benchmarks | `contextra`, `engine`, `ports`, `rank`, `store`, `text`, `types`, `vector` | nein | vorhanden |
| `tests/arch` | T | Architektur- und Unsafe-Insel-Gate | – | nein | vorhanden |

**Später (nach Freigabe 1.0, je mit Aufnahmekriterien §3.3):** `contextra-py` (PyO3, nach API-Freeze), `privacy-lite` (PII-Erkennung, nur bei belegtem Bedarf). `contextra-mcp` verliert sein eigenes Binary; `contextra-mcp-server` lebt bis zur Umstellung als Alias weiter.

### 3.2 Rückbau (unverändert gegenüber v3.2, sofern nicht erledigt)

1. `crates/contextra-db/` aufgelöst (`E-52`); `contextra` und `contextra-bench` binden `contextra-engine` (`D-28`, `E-51`).
1a. `D-77`/`D-82`/`D-83`/`D-85`: `contextra-rank` → `engine/src/search/fusion/` (`V1`); `contextra-mvcc` → `store/src/txn/` (**Umzug erledigt**, `E-55`; Rückbau SSI-Validator `ssi.rs`/`committed.rs`/Coarsening/`ReadSet` per `D-83` folgt in `V3`), `contextra-sync` → `store/src/sync.rs`, `WalObserver`/`ObserverRegistry`/`AsyncObserverAdapter`/`BoundedObserverWorker` gelöscht (`D-82`), leeres Feature `encryption-at-rest` gelöscht (`D-85`) (`V3`); `contextra-checkpoint` → `store/src/checkpoint/` und `vector/persistence/durable.rs` → `contextra-sys` (`D-27`/`D-84`) (`V4`).
2. Toter Code nach `D-29`…`D-31`, `D-33`, `D-34` (Compliance-Mantel, Alt-Purger, `vault`/`mlock`, Lizenz-Gate, `diskann`, `quantize_rabitq`, tote `graph`-/`rank`-Module, `bincode`, `flatbuffers`).
3. `contextra-mcp`: das Mock-only-Provider-Gerüst in `config.rs` entfällt zugunsten der Provider-Fabrik aus `D-48`.

### 3.3 Aufnahmekriterien für neue oder zurückgeholte Crates

Ein Crate wird nur Workspace-Member, wenn im selben PR: (1) `capabilities.toml` und §3.1 synchron sind; (2) jeder Parser fremder Daten ein Fuzz-Target hat, das in CI baut; (3) mindestens ein Benchmark mit Schwelle aus §10 existiert; (4) CI auf Linux, macOS und Windows grün ist; (5) optionale Abhängigkeiten hinter Features liegen; (6) eine Zeilenobergrenze im PR begründet ist.

**Befristete Ausnahme (`E-47`, präzisiert `D-85`).** `contextra-gui` und das Grundgerüst `contextra-cli` sind Member, obwohl (3) Benchmark und (4) CI auf drei OS noch fehlen. Für `contextra-cli` ist beides Abnahmebedingung für `F0.4`/`F0.5`. `contextra-gui` bleibt hinter Feature `gui` (Default aus) und ist **nicht Teil der Freigabe 1.0** bis eine Advisory-freie `eframe`-Version vorliegt (`D-85`).

### 3.4 Archiv (Stand 10.11.2026, Commit `b0ec208dc`)

Das frühere Verzeichnis `crates/archive/` war bitgleich mit `crates/` in Commit `b0ec208dc` und wurde am 2026-12-03 gelöscht; der Stand bleibt über Git abrufbar (`D-62`). Was übernommen wird, steht mit Datei, Zeilen, Ziel-WP und nötiger Anpassung in `docs/archiv-extrakt-2026-11-10.md`:

| Archiv-Quelle (`b0ec208dc:crates/…`) | Übernahme nach | WP |
| --- | --- | --- |
| `contextra-ingest/src/{limits,ir,extractor,registry,pipeline,detect}`, `formats/text`, `chunking/prose` | `contextra-ingest` | `F0.4` |
| `contextra-ingest/src/{safe,formats/{pdf,docx,email},chunking/{paged,email}}`, Tests, Fuzz | `contextra-ingest` | `F2.1` |
| `contextra-privacy/src/entity_recognizer.rs` (nur Erkenner) | `contextra-ingest` Feature `pii` | `F2.1` |
| `contextra-agent/src/dlq.rs` (nur Muster) | Ingest-Fehlerliste | `F2.1` |
| `contextra-durable-fs/src/lib.rs:50-110` (`FsClass`, Cloud-Sync-Pfade) | `contextra-sys`, ergänzt um echte FS-Erkennung | `F1.3` |
| `contextra-mcp/src/config.rs:17-60`, `Cargo.toml` (Features) | `contextra-cli`, `contextra-mcp` | `F0.2` |
| alle übrigen Crates | – | nicht übernommen (`D-61`, `D-64`) |

---

## 4. Engineering-Regeln (R-1 bis R-12)

- **R-1 Zero-Panic & Lints.** Workspace-Lints (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock` = `deny`) bleiben. Verbindliches Compiler-Gate (`D-85`): `cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` (`-F`/`--forbid` lehnt jedes `#[allow(...)]` im Produktionscode per `E0453` ab und ersetzt Python-Panic-Scanner sowie `.panic-baseline.json`). Die letzten Produktions-`.expect()` in `crates/contextra-graph/src/csr/inner/cow.rs` entfallen. **Kein stilles Verwerfen (`D-93`):** Zweites Gate auf demselben Umfang: `cargo clippy --workspace --lib --bins --locked -- -D clippy::let_underscore_must_use -D clippy::disallowed_methods -F clippy::let_underscore_future`. `clippy.toml` verbietet zusätzlich `core::result::Result::ok` und `core::result::Result::unwrap_or_default`. Ausnahmen nur als `#[expect(<lint>, reason = "D-93/<kategorie>: <grund>")]` mit Kategorie aus der geschlossenen Liste in `D-93`. `tests/arch` prüft die Kategorie und eine Obergrenze je Crate, die nur sinken darf.
- **R-2 Unsafe-Inseln und Geheimnisse.** `#![forbid(unsafe_code)]` außer in `contextra-sys` und `contextra-simd`; jeder Block mit `// SAFETY:`. Typen mit Schlüsselmaterial (`KeyManager`, Teilschlüssel, DEK/KEK nach `D-63`) implementieren weder `Clone`, `Default` noch `Serialize` und nur ein geschwärztes `Debug`; `tests/arch` prüft das per Typliste (`E-57`).
- **R-3 Determinismus.** Zeit über `Clock`, Zufall über `Rng`, keine `std::collections::HashMap`/`HashSet` in Entscheidungslogik; persistente Strukturen `BTreeMap`/`BTreeSet`.
- **R-4 Durable Write (`INV-FSYNC-1`, präzisiert `D-84`).** `DirLock` über `File::try_lock` ohne Unlink-on-Drop; `write_atomic` mit `.{ziel}.{pid}.{counter}.tmp`; nach fehlgeschlagenem `sync_all`/`sync_data`/`sync_dir` (echter I/O-Fehler `Err`) ist der Handle vergiftet (`ContextraError::Poisoned`), **kein** zweiter `fsync`. `contextra_sys::sync_dir` liefert `Result<DirSyncStatus>` (`Synced | UnsupportedOnPlatform`): Windows liefert `Ok(DirSyncStatus::UnsupportedOnPlatform)` zusammen mit `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)` und setzt `Health.dir_sync = Unproven`, vergiftet den Store aber **nicht**. `ContextraError::DirSyncUnavailable` wird nur bei expliziter Strikt-Anforderung (`require_proven_dir_sync = true`) zurückgegeben.
- **R-5 Lock-Ordnung.** Ring 0 ohne `tokio`; kein `.await` unter synchronem Lock. Store-Rangordnung am Übergangs-HEAD (unter `debug_assertions` geprüft): `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 200 COMMIT_MUTEX → 250 PENDING_COMMIT_QUEUE → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 450 WAL_PTR_RWLOCK → 500 WAL_TRUNCATE → 550 WAL_HMAC → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 850 DOCUMENT_INTENT → 900 OBSERVER_REGISTRY → 950 BLOCK_CACHE → 960 ERASURE_GATE`. **Ziel ab `V3` (`D-80`/`D-82`):** `COMMIT_MUTEX`, `PENDING_COMMIT_QUEUE`, `WAL_TRUNCATE`, `WAL_HMAC`, `DOCUMENT_INTENT` und `OBSERVER_REGISTRY` entfallen (ersetzt durch Einzelschreiber-WAL-Writer-Aktor und Applier-Task); es verbleiben `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 450 WAL_PTR_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE`. Neue Locks aus `D-55` (`BudgetLedger`) sind lock-frei (`AtomicU64`).
- **R-6 Fehlerdesign.** `const _: () = assert!(size_of::<ContextraError>() <= 24);`. Neue Varianten am Ende: `Poisoned { reason: Box<str> }`, `DurabilityOutcomeUnknown { reason: Box<str> }`, `DirSyncUnavailable { path: Box<str> }`, **`Overloaded { retry_after_ms: u32 }`**, **`ReadOnlyDegraded`**, **`ModelMismatch(Box<ModelMismatchDetail>)`**, **`UnsupportedFilesystem { class: FsClass }`**, **`UnsupportedStoreVersion { found: Box<str> }`**, **`WalTailAmbiguous(Box<WalTailAmbiguousDetail>)`**, **`WalApplyFailed { seq: u64 }`**, **`SnapshotExpired { seq: u64 }`** (`D-55`, `D-48`, `D-57`, `D-81`, `D-90`, `D-92`, `D-103`). `NeedsMigration` entfällt (`D-92`, nie im Code).
- **R-7 Supply Chain.** 0 Advisory-Ausnahmen ab `F1.5` (`bincode` in `types` und `text` entfernt, in `graph` hinter Feature / in `F3.7` ersetzt; `deny.toml` `advisories.ignore = []` mit CI-Ablaufdatum-Check für befristete Alt-Einträge); kein `bincode`, `flatbuffers`, `sled`, `scc`, `lru`, `ed25519-dalek`. Neue schwere Abhängigkeiten (Parser, `reqwest`) nur hinter Features in Ring 2.
- **R-8 Prüfsummen.** CRC-32 IEEE (`crc32fast`) für Frames, Blöcke, Header; BLAKE3 für Vollintegrität und Inhalts-Hashes (`content_hash`, `D-51`); XXH3 nur für nicht-kryptografische Hot-Path-Hashes (`D-41`).
- **R-9 Build-Profile.** `[profile.release]` `lto = "thin"`, `overflow-checks = true`; `[profile.bench]` erbt `overflow-checks = true` unverändert (`D-87`, identische Semantik wie Produktion); `[profile.release-dist]` `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`; Test-Binaries ≤ 8 je Crate.
- **R-10 Fehlerpfad bei I/O (`D-56`, `D-55`).** `fsync`-EIO im WAL ⇒ alle Commits des Batches `DurabilityOutcomeUnknown`, Engine `Poisoned`, kein Retry. ENOSPC bei Flush, Compaction oder WAL-Anhang ⇒ Job-Abbruch mit Aufräumen, Engine `ReadOnlyDegraded` (Reads laufen, Writes erhalten den Fehler, `erase` bleibt möglich). `erase` nutzt dann die Neuschreib-Reserve `RESERVE` (`erase_reserve_bytes` = 2 × `max_rewrite_file_bytes`, Default 128 MiB, beim Öffnen mit echten Nullbytes angelegt); reicht sie nicht, bleibt der Job `Pending { blocker: NoSpace }`, nie fälschlich `Sealed`. Auf Copy-on-Write-Dateisystemen ist die Reserve `Unproven` (`D-98`). CRC-Fehler mitten im Log ⇒ fail-stop mit `WalCorruption { segment, offset }`, keine stille Kürzung.
- **R-11 Abnahme gegen das Produkt.** Jedes Produktversprechen aus §1 hat einen Test gegen das Release-Binary ohne Testfeatures (§10.4). Tests mit Mock-Embedder ersetzen ihn nicht.
- **R-12 Rot-Probe je Gate.** Jedes neue Gate (Test, Bench-Schwelle, Lint-Skript) wird im PR einmal absichtlich gebrochen; der rote Lauf steht im PR-Bericht.

---
